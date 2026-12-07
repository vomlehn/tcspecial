//! tcs-memory: the memory tcspecial maps, measured and held to baselines
//! committed with the tree.
//!
//! tcspecial locks everything it maps, so what it maps is what a vehicle
//! must have room to lock, and memory it grows by is memory a vehicle sized
//! for it last year has not got. A [`Measurement`] is what one tcspecial
//! maps running one configuration, part by part and node by node, as it
//! answers QUERY_THREADS: see [`measure`], which starts tcspecial and asks
//! it, and [`measure::of_answer`], which reads an answer saved from Yamcs, as
//! a vehicle's is. A [`baseline::Baseline`] is a measurement written down,
//! under `baselines/memory/`, for one configuration, target and build; and
//! [`compare`] says what has grown past one, by more than
//! [`compare::tolerance`], and what to do about it.
//!
//! Baselines are for release builds only: a debug build maps several times
//! the code, and no vehicle flies one.

pub mod baseline;
pub mod compare;
pub mod measure;

pub use measure::Measurement;

/// What the build tcs-memory is part of was made with, which names a
/// baseline: tcs-memory is built in the same cargo run as the tcspecial
/// beside it, so these are that tcspecial's too.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Build {
    /// The target triple, as `x86_64-unknown-linux-gnu`.
    pub target: String,
    /// The profile, `release` or `debug`.
    pub profile: String,
    /// The compiler flags, separated by spaces; empty where there are none.
    pub rustflags: String,
    /// tcspecial's features, separated by commas, or `default`.
    pub features: String,
    /// The compiler's version, as `rustc -V` says it.
    pub rustc: String,
}

impl Build {
    /// The build tcs-memory is part of.
    ///
    /// # Arguments
    ///
    /// * `features` - tcspecial's features, which tcs-memory cannot know of
    ///                itself: `default` where it was built with its own.
    ///
    /// # Returns
    ///
    /// The build.
    pub fn this(features: &str) -> Build {
        Build {
            target: env!("TCS_MEMORY_TARGET").to_string(),
            profile: env!("TCS_MEMORY_PROFILE").to_string(),
            rustflags: env!("TCS_MEMORY_RUSTFLAGS").to_string(),
            features: features.to_string(),
            rustc: env!("TCS_MEMORY_RUSTC").to_string(),
        }
    }

    /// The build's name among an example's baselines for a target: the
    /// profile, then the features where they are not the default, then a
    /// digest of the flags where there are any. Two builds whose code can
    /// differ have two names, and so two baselines; the compiler's version
    /// is written in the baseline but is not in its name, since a new
    /// compiler is the same build made better or worse, which is what a
    /// baseline is there to show.
    ///
    /// # Returns
    ///
    /// The name, as `release` or `release-visual-flags-1a2b3c4d`.
    pub fn name(&self) -> String {
        let mut name = self.profile.clone();
        if self.features != "default" && !self.features.is_empty() {
            name.push('-');
            name.push_str(&self.features.replace(',', "-"));
        }
        let flags = self.rustflags.trim();
        if !flags.is_empty() {
            name.push_str(&format!("-flags-{:08x}", fnv32(flags.as_bytes())));
        }
        name
    }

    /// Whether baselines are kept for this build: release builds only.
    pub fn is_release(&self) -> bool {
        self.profile == "release"
    }
}

/// The 32-bit FNV-1a hash of some bytes: a short name for a set of flags
/// that is the same on every machine and in every release of Rust, which
/// the standard library's hashers are not.
///
/// # Arguments
///
/// * `bytes` - What to hash.
///
/// # Returns
///
/// The hash.
fn fnv32(bytes: &[u8]) -> u32 {
    bytes.iter().fold(0x811c_9dc5u32, |hash, &b| {
        (hash ^ u32::from(b)).wrapping_mul(0x0100_0193)
    })
}

/// A size as people read one: in KiB, or in MiB from ten of those.
///
/// # Arguments
///
/// * `bytes` - The size.
///
/// # Returns
///
/// The size, with its unit.
pub fn shown(bytes: u64) -> String {
    let kib = bytes / 1024;
    if kib >= 10 * 1024 {
        format!("{:.1} MiB", bytes as f64 / (1024.0 * 1024.0))
    } else {
        format!("{kib} KiB")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A build of the default features and no flags is named by its
    /// profile alone; features and flags each add to the name, the flags
    /// by a digest that does not change from run to run.
    #[test]
    fn a_build_is_named_by_what_can_change_its_code() {
        let mut build = Build {
            target: "x86_64-unknown-linux-gnu".into(),
            profile: "release".into(),
            rustflags: String::new(),
            features: "default".into(),
            rustc: "rustc 1.0.0".into(),
        };
        assert_eq!(build.name(), "release");
        build.features = "visual,gpio".into();
        assert_eq!(build.name(), "release-visual-gpio");
        build.features = "default".into();
        build.rustflags = "-C target-cpu=native".into();
        let named = build.name();
        assert!(named.starts_with("release-flags-"), "{named}");
        assert_eq!(named, build.name());
        build.rustc = "rustc 2.0.0".into();
        assert_eq!(named, build.name(), "the compiler is not in the name");
    }

    /// Sizes are shown in KiB below ten MiB and in MiB from there.
    #[test]
    fn sizes_are_shown_as_people_read_them() {
        assert_eq!(shown(4096), "4 KiB");
        assert_eq!(shown(7 * 1024 * 1024), "7168 KiB");
        assert_eq!(shown(12 * 1024 * 1024), "12.0 MiB");
    }
}
