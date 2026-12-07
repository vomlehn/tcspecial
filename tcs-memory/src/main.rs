//! tcs-memory: what tcspecial maps, held to the baselines committed under
//! `baselines/memory/`. The command line only; what it does is the
//! library's.

use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::time::Duration;

use tcs_memory::baseline::{self, Baseline};
use tcs_memory::{compare, measure, Build, Measurement};
use tcsprotocol::graph::Graph;

/// What the program is run as, and what it says when run otherwise.
const USAGE: &str = "\
Usage: tcs-memory check  [OPTION]... CONFIGURATION...
       tcs-memory review [OPTION]... CONFIGURATION...
       tcs-memory accept [OPTION]... CONFIGURATION...
       tcs-memory -h | --help

Measures what tcspecial maps running each configuration -- it is started
with --no-memlock, asked QUERY_THREADS once it answers, and stopped -- and
holds it to the configuration's baseline for this target and build, under
baselines/memory/. Release builds only.

  check   warns of every figure grown past its baseline by more than 2%
          or 32 KiB, whichever is more, with what to do about it
  review  shows every figure beside its baseline's, and writes nothing
  accept  writes the measurements as the baselines, and prints the git
          commands that commit and push them

Options:
  --baselines DIR   where the baselines are (baselines/memory)
  --tcspecial PATH  the tcspecial to run (the one beside tcs-memory)
  --features LIST   the features tcspecial was built with, separated by
                    commas (default)
  --answer FILE     measure from an answer to QUERY_THREADS saved from
                    Yamcs, as the memusage example's --save writes one, and
                    run nothing; one configuration, the one it answered
                    under
  --target TRIPLE   with --answer, the target the vehicle's tcspecial was
                    built for (this build's)
  --rustflags FLAGS with --answer, the flags it was built with (none)
  -h, --help        print this message and exit

Exit status: 0 nothing grew past its baseline, or there was none; 1 a
check found growth; 2 the command line was wrong, or something could not
be measured, read or written.";

/// What is asked of the program.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Asked {
    /// Warn of growth.
    Check,
    /// Show every figure.
    Review,
    /// Write the baselines.
    Accept,
}

/// The command line, read.
struct Line {
    /// What is asked.
    asked: Asked,
    /// Where the baselines are.
    baselines: PathBuf,
    /// The tcspecial to run.
    tcspecial: PathBuf,
    /// The build measured.
    build: Build,
    /// An answer saved from Yamcs, measured instead of running tcspecial.
    answer: Option<PathBuf>,
    /// The configurations.
    configurations: Vec<PathBuf>,
    /// The options as they were given, to repeat in the command that
    /// accepts what was measured.
    options: Vec<String>,
}

/// Reads the command line.
///
/// # Arguments
///
/// * `args` - The arguments, the program's name left out.
///
/// # Returns
///
/// The line; `Ok(None)` where `--help` was asked for.
///
/// # Errors
///
/// What is wrong with it, to print before the usage.
fn line(args: &[String]) -> Result<Option<Line>, String> {
    if args.iter().any(|a| a == "-h" || a == "--help") {
        return Ok(None);
    }
    let Some((first, rest)) = args.split_first() else {
        return Err("say what to do: check, review or accept".into());
    };
    let asked = match first.as_str() {
        "check" => Asked::Check,
        "review" => Asked::Review,
        "accept" => Asked::Accept,
        other => {
            return Err(format!(
                "{other} is not check, review or accept: say one of them"
            ))
        }
    };
    let beside = std::env::current_exe()
        .ok()
        .and_then(|exe| exe.parent().map(|d| d.join("tcspecial")))
        .unwrap_or_else(|| PathBuf::from("tcspecial"));
    let mut baselines = PathBuf::from("baselines/memory");
    let mut tcspecial = beside;
    let mut features = "default".to_string();
    let mut answer = None;
    let mut target = None;
    let mut rustflags = None;
    let mut configurations = Vec::new();
    let mut options = Vec::new();
    let mut at = rest.iter();
    while let Some(arg) = at.next() {
        let (flag, inline) = match arg.split_once('=') {
            Some((f, v)) if f.starts_with("--") => (f, Some(v.to_string())),
            _ => (arg.as_str(), None),
        };
        let mut value = || {
            let v = inline
                .clone()
                .or_else(|| at.next().cloned())
                .ok_or_else(|| format!("{flag} wants a value: give one"))?;
            options.push(format!("{flag}={v}"));
            Ok::<String, String>(v)
        };
        match flag {
            "--baselines" => baselines = PathBuf::from(value()?),
            "--tcspecial" => tcspecial = PathBuf::from(value()?),
            "--features" => features = value()?,
            "--answer" => answer = Some(PathBuf::from(value()?)),
            "--target" => target = Some(value()?),
            "--rustflags" => rustflags = Some(value()?),
            f if f.starts_with('-') => {
                return Err(format!("{f} is no option of tcs-memory's"))
            }
            _ => configurations.push(PathBuf::from(arg)),
        }
    }
    if configurations.is_empty() {
        return Err("name a configuration to measure".into());
    }
    let mut build = Build::this(&features);
    match &answer {
        Some(_) => {
            if configurations.len() != 1 {
                return Err("--answer is one answer: name the one \
                            configuration it answered under"
                    .into());
            }
            // A vehicle's answer is of the build flown, which is a release
            // build, and of its own target.
            build.profile = "release".into();
            if let Some(target) = target {
                build.target = target;
            }
            build.rustflags = rustflags.unwrap_or_default();
        }
        None => {
            if target.is_some() || rustflags.is_some() {
                return Err("--target and --rustflags say what an --answer \
                            was measured in: a tcspecial run here is this \
                            build's"
                    .into());
            }
        }
    }
    Ok(Some(Line {
        asked,
        baselines,
        tcspecial,
        build,
        answer,
        configurations,
        options,
    }))
}

/// Measures one configuration, as the line says: from the saved answer, or
/// by running tcspecial.
///
/// # Arguments
///
/// * `line`          - The command line.
/// * `configuration` - The configuration.
///
/// # Returns
///
/// The measurement.
///
/// # Errors
///
/// Why it could not be measured.
fn measured(line: &Line, configuration: &Path) -> Result<Measurement, String> {
    match &line.answer {
        Some(file) => {
            let text = std::fs::read_to_string(file)
                .map_err(|e| format!("{}: {e}", file.display()))?;
            let graph = Graph::load(configuration)
                .map_err(|e| format!("{}: {e}", configuration.display()))?;
            measure::of_answer(&text, &graph)
                .map_err(|e| format!("{}: {e}", file.display()))
        }
        None => measure::measure(
            &line.tcspecial,
            configuration,
            Duration::from_secs(30),
        ),
    }
}

/// Does what the line asks of each configuration, printing what it found.
///
/// # Arguments
///
/// * `line` - The command line.
///
/// # Returns
///
/// The exit status `USAGE` describes.
fn run(line: &Line) -> u8 {
    if !line.build.is_release() {
        let say = format!(
            "tcs-memory: this is a {} build, and baselines are kept for \
             release builds only: build with --release",
            line.build.profile
        );
        if line.asked == Asked::Check {
            println!("note: {say}");
            return 0;
        }
        eprintln!("{say}");
        return 2;
    }
    let mut status = 0;
    let mut written = Vec::new();
    for configuration in &line.configurations {
        let shown = configuration.display().to_string();
        let example = baseline::example_of(configuration);
        let file = baseline::path_of(&line.baselines, &example, &line.build);
        let now = match measured(line, configuration) {
            Ok(now) => now,
            Err(why) => {
                eprintln!("tcs-memory: {why}");
                status = 2;
                continue;
            }
        };
        let was = match Baseline::read(&line.baselines, &example, &line.build) {
            Ok(was) => was,
            Err(why) => {
                eprintln!("tcs-memory: {why}");
                status = 2;
                continue;
            }
        };
        match line.asked {
            Asked::Check => match &was {
                None => println!(
                    "note: {shown} has no baseline for {} on {}, {}: \
                     `tcs-memory accept {shown}` writes one",
                    line.build.name(),
                    line.build.target,
                    file.display()
                ),
                Some(was) => {
                    let mut accept = vec!["tcs-memory accept".to_string()];
                    accept.extend(line.options.iter().cloned());
                    accept.push(shown.clone());
                    let (text, grew) = compare::report(
                        was,
                        &now,
                        &file.display().to_string(),
                        &shown,
                        &accept.join(" "),
                    );
                    print!("{text}");
                    if grew && status == 0 {
                        status = 1;
                    }
                }
            },
            Asked::Review => {
                println!(
                    "{shown} ({}, {}), held to {}:",
                    line.build.name(),
                    line.build.target,
                    file.display()
                );
                print!(
                    "{}",
                    compare::review(was.as_ref().map(|b| &b.measured), &now)
                );
                println!("  (* past its tolerance, 2% or 32 KiB)");
            }
            Asked::Accept => {
                let baseline = Baseline {
                    example,
                    build: line.build.clone(),
                    measured: now,
                };
                match baseline.write(&line.baselines) {
                    Ok(path) => {
                        println!("wrote {}", path.display());
                        written.push(path);
                    }
                    Err(why) => {
                        eprintln!("tcs-memory: {why}");
                        status = 2;
                    }
                }
            }
        }
    }
    if line.asked == Asked::Review {
        println!(
            "To make these the baselines: tcs-memory accept, with the same \
             arguments."
        );
    }
    if !written.is_empty() {
        let paths: Vec<String> =
            written.iter().map(|p| p.display().to_string()).collect();
        let paths = paths.join(" ");
        println!(
            "A baseline holds a build to it only once it is pushed. Commit \
             and push them:\n  git add -- {paths}\n  git commit -m \
             \"Accept tcspecial's memory baselines\" -- {paths}\n  git push"
        );
    }
    status
}

/// Reads the command line and does what it asks.
///
/// # Returns
///
/// The exit status `USAGE` describes.
fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match line(&args) {
        Ok(None) => {
            println!("{USAGE}");
            ExitCode::SUCCESS
        }
        Ok(Some(line)) => ExitCode::from(run(&line)),
        Err(why) => {
            eprintln!("tcs-memory: {why}\n\n{USAGE}");
            ExitCode::from(2)
        }
    }
}
