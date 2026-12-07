//! A measurement written down: one configuration's, on one target, in one
//! build, committed under `baselines/memory/` so that every later build is
//! held to it.
//!
//! One file each, `EXAMPLE/TARGET/BUILD.yaml`, so that a new baseline for
//! one changes one file, and git's history of the file is the history of
//! what that tcspecial maps.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use crate::{Build, Measurement};

/// A baseline: what was measured, and of what.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Baseline {
    /// The configuration's name: its file's, without the extension.
    pub example: String,
    /// The build it was measured in.
    pub build: Build,
    /// What was measured.
    pub measured: Measurement,
}

/// A baseline as its file says it.
#[derive(Debug, serde::Deserialize)]
#[serde(rename_all = "kebab-case", deny_unknown_fields)]
struct File {
    /// The configuration's name.
    example: String,
    /// The target triple.
    target: String,
    /// The profile.
    profile: String,
    /// The compiler flags.
    rustflags: String,
    /// tcspecial's features.
    features: String,
    /// The compiler's version.
    rustc: String,
    /// Everything mapped.
    mapped: u64,
    /// Each part, by name.
    parts: BTreeMap<String, u64>,
    /// What each node built, by its thread's name.
    #[serde(default)]
    built: BTreeMap<String, u64>,
    /// The deepest node thread.
    deepest_node: u64,
    /// The node threads' stack.
    node_stack: u64,
}

/// Where an example's baseline for a build is kept.
///
/// # Arguments
///
/// * `under`   - The baselines' directory, `baselines/memory`.
/// * `example` - The configuration's name.
/// * `build`   - The build.
///
/// # Returns
///
/// `UNDER/EXAMPLE/TARGET/BUILD.yaml`.
pub fn path_of(under: &Path, example: &str, build: &Build) -> PathBuf {
    under
        .join(example)
        .join(&build.target)
        .join(format!("{}.yaml", build.name()))
}

/// A configuration's name, as its baselines are filed under: its file's
/// name without the extension.
///
/// # Arguments
///
/// * `configuration` - The configuration's file.
///
/// # Returns
///
/// The name.
pub fn example_of(configuration: &Path) -> String {
    configuration
        .file_stem()
        .map_or_else(String::new, |s| s.to_string_lossy().into_owned())
}

impl Baseline {
    /// The baseline's file, as it is committed: what was measured, and the
    /// build, each figure in bytes.
    ///
    /// # Returns
    ///
    /// The text, in YAML.
    pub fn text(&self) -> String {
        let b = &self.build;
        let m = &self.measured;
        let mut text = format!(
            "# What tcspecial maps running the {} configuration, measured by\n\
             # tcs-memory: see docs/tcs-memory.rst. Written by `tcs-memory\n\
             # accept`; commit and push it, and change it only by accepting a\n\
             # new measurement. Every figure is in bytes.\n\
             example: {}\n\
             target: {}\n\
             profile: {}\n\
             rustflags: {:?}\n\
             features: {:?}\n\
             rustc: {:?}\n\
             mapped: {}\n\
             parts:\n",
            self.example,
            self.example,
            b.target,
            b.profile,
            b.rustflags,
            b.features,
            b.rustc,
            m.mapped
        );
        for (part, bytes) in &m.parts {
            text.push_str(&format!("  {part}: {bytes}\n"));
        }
        if m.built.is_empty() {
            text.push_str("built: {}\n");
        } else {
            text.push_str("built:\n");
            for (node, bytes) in &m.built {
                text.push_str(&format!("  {node:?}: {bytes}\n"));
            }
        }
        text.push_str(&format!(
            "deepest-node: {}\nnode-stack: {}\n",
            m.deepest_node, m.node_stack
        ));
        text
    }

    /// A baseline from its file's text.
    ///
    /// # Arguments
    ///
    /// * `text` - The text.
    ///
    /// # Returns
    ///
    /// The baseline. Its parts are in the order `tcsmoc::memory::Part::ALL`
    /// gives them, and its nodes in their names' order.
    ///
    /// # Errors
    ///
    /// What is wrong with the text, as the YAML reader says it.
    pub fn of_text(text: &str) -> Result<Baseline, String> {
        let file: File =
            serde_norway::from_str(text).map_err(|e| e.to_string())?;
        let mut parts = Vec::new();
        for part in tcsmoc::memory::Part::ALL {
            let bytes = file.parts.get(part.name()).copied().unwrap_or(0);
            parts.push((part.name().to_string(), bytes));
        }
        if let Some(unknown) = file
            .parts
            .keys()
            .find(|name| tcsmoc::memory::Part::named(name).is_none())
        {
            return Err(format!(
                "parts: {unknown} is no part tcs-memory knows: accept a new \
                 measurement to write the file again"
            ));
        }
        Ok(Baseline {
            example: file.example,
            build: Build {
                target: file.target,
                profile: file.profile,
                rustflags: file.rustflags,
                features: file.features,
                rustc: file.rustc,
            },
            measured: Measurement {
                mapped: file.mapped,
                parts,
                built: file.built.into_iter().collect(),
                deepest_node: file.deepest_node,
                node_stack: file.node_stack,
            },
        })
    }

    /// Reads an example's baseline for a build, where there is one.
    ///
    /// # Arguments
    ///
    /// * `under`   - The baselines' directory.
    /// * `example` - The configuration's name.
    /// * `build`   - The build.
    ///
    /// # Returns
    ///
    /// The baseline, or `None` where none has been accepted.
    ///
    /// # Errors
    ///
    /// The file and what is wrong with it, where it cannot be read.
    pub fn read(
        under: &Path,
        example: &str,
        build: &Build,
    ) -> Result<Option<Baseline>, String> {
        let path = path_of(under, example, build);
        match std::fs::read_to_string(&path) {
            Ok(text) => Baseline::of_text(&text)
                .map(Some)
                .map_err(|e| format!("{}: {e}", path.display())),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
            Err(e) => Err(format!("{}: {e}", path.display())),
        }
    }

    /// Writes the baseline to its file, making its directories.
    ///
    /// # Arguments
    ///
    /// * `under` - The baselines' directory.
    ///
    /// # Returns
    ///
    /// The file written.
    ///
    /// # Errors
    ///
    /// The file and why it could not be written.
    pub fn write(&self, under: &Path) -> Result<PathBuf, String> {
        let path = path_of(under, &self.example, &self.build);
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir)
                .map_err(|e| format!("{}: {e}", dir.display()))?;
        }
        std::fs::write(&path, self.text())
            .map_err(|e| format!("{}: {e}", path.display()))?;
        Ok(path)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A baseline of a build with flags, and a node of each kind.
    ///
    /// # Returns
    ///
    /// The baseline.
    pub(crate) fn sample() -> Baseline {
        Baseline {
            example: "ping".into(),
            build: Build {
                target: "x86_64-unknown-linux-gnu".into(),
                profile: "release".into(),
                rustflags: "-C opt-level=s".into(),
                features: "default".into(),
                rustc: "rustc 1.93.0 (abc 2026-01-01)".into(),
            },
            measured: Measurement {
                mapped: 7_340_032,
                parts: tcsmoc::memory::Part::ALL
                    .into_iter()
                    .zip(1u64..)
                    .map(|(p, n)| (p.name().to_string(), n * 4096))
                    .collect(),
                built: vec![
                    ("ground link pinger".into(), 141_312),
                    ("node pinger".into(), 2_048),
                ],
                deepest_node: 7_340,
                node_stack: 65_536,
            },
        }
    }

    /// What is written is read back the same, and is filed under its
    /// example, target and build.
    #[test]
    fn a_baseline_is_written_and_read_back() {
        let dir = tempfile::tempdir().expect("a directory");
        let baseline = sample();
        let path = baseline.write(dir.path()).expect("written");
        assert!(path.starts_with(
            dir.path().join("ping").join("x86_64-unknown-linux-gnu")
        ));
        let name = path.file_name().unwrap().to_string_lossy().into_owned();
        assert!(name.starts_with("release-flags-"), "{name}");
        let read = Baseline::read(dir.path(), "ping", &baseline.build)
            .expect("read")
            .expect("there");
        assert_eq!(read, baseline);
    }

    /// A build with no baseline has none, which is not an error; a file
    /// naming a part there is none of is refused, saying how to mend it.
    #[test]
    fn a_missing_or_strange_baseline_is_told_apart() {
        let dir = tempfile::tempdir().expect("a directory");
        let baseline = sample();
        assert_eq!(
            Baseline::read(dir.path(), "ping", &baseline.build),
            Ok(None)
        );
        let text = baseline.text().replace("  other:", "  elsewhere:");
        let e = Baseline::of_text(&text).expect_err("refused");
        assert!(e.contains("elsewhere") && e.contains("accept"), "{e}");
    }

    /// A configuration's baselines are filed under its file's name.
    #[test]
    fn an_example_is_named_by_its_file() {
        assert_eq!(example_of(Path::new("examples/ping/ping.ytcs")), "ping");
    }
}
