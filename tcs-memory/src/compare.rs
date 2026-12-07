//! What has grown past a baseline, and what to do about it.
//!
//! Each figure -- what is mapped, each part, what each node built -- is
//! held to its baseline's by [`tolerance`]: 2% of it, or 32 KiB, whichever
//! is more. Less than that is a measurement's own wobble, a heap figure
//! moving with when a thread happened to run. A figure that has grown by
//! more is told with what to do: find the growth, accept it as the new
//! baseline, or run the vehicle with what it now maps.

use crate::baseline::Baseline;
use crate::{shown, Measurement};

/// The least a figure is allowed to move by, in bytes.
pub const LEAST: u64 = 32 * 1024;

/// How far a figure may move from its baseline before it is told of: 2%
/// of it, or [`LEAST`], whichever is more.
///
/// # Arguments
///
/// * `was` - The baseline's figure, in bytes.
///
/// # Returns
///
/// The bytes it may move by.
pub fn tolerance(was: u64) -> u64 {
    (was / 50).max(LEAST)
}

/// One figure that moved past its tolerance.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Change {
    /// What it is: `mapped`, a part's name, or `built` and a node's
    /// thread, as `built node pinger`.
    pub what: String,
    /// The baseline's figure, in bytes; nought for a node it had not got.
    pub was: u64,
    /// This measurement's, in bytes; nought for a node it has not got.
    pub now: u64,
}

impl Change {
    /// Whether it grew.
    pub fn grew(&self) -> bool {
        self.now > self.was
    }

    /// The change as a line of a table: the figure, both sizes, and by how
    /// much it moved of how much it may.
    ///
    /// # Returns
    ///
    /// The line, without a newline.
    pub fn line(&self) -> String {
        let by = self.now.abs_diff(self.was);
        let sign = if self.grew() { '+' } else { '-' };
        format!(
            "  {:<28} {:>10} -> {:>10}  ({sign}{}; allowed {})",
            self.what,
            shown(self.was),
            shown(self.now),
            shown(by),
            shown(tolerance(self.was))
        )
    }
}

/// Every figure of a measurement, by name: what is mapped, the parts, and
/// what each node built.
///
/// # Arguments
///
/// * `m` - The measurement.
///
/// # Returns
///
/// Each figure's name and bytes.
fn figures(m: &Measurement) -> Vec<(String, u64)> {
    let mut all = vec![("mapped".to_string(), m.mapped)];
    all.extend(m.parts.iter().cloned());
    all.extend(m.built.iter().map(|(n, b)| (format!("built {n}"), *b)));
    all
}

/// Every figure that has moved past its tolerance, the baseline's order
/// first and then what only this measurement has.
///
/// # Arguments
///
/// * `was` - The baseline's measurement.
/// * `now` - This one.
///
/// # Returns
///
/// The changes, grown and shrunk alike.
pub fn changes(was: &Measurement, now: &Measurement) -> Vec<Change> {
    let before = figures(was);
    let after = figures(now);
    let mut names: Vec<&String> = before.iter().map(|(n, _)| n).collect();
    for (n, _) in &after {
        if !names.contains(&n) {
            names.push(n);
        }
    }
    let of = |all: &[(String, u64)], name: &str| {
        all.iter().find(|(n, _)| n == name).map_or(0, |(_, b)| *b)
    };
    names
        .into_iter()
        .map(|name| Change {
            what: name.clone(),
            was: of(&before, name),
            now: of(&after, name),
        })
        .filter(|c| c.now.abs_diff(c.was) > tolerance(c.was))
        .collect()
}

/// `n` rounded up to a multiple of `step`.
///
/// # Arguments
///
/// * `n`    - The number.
/// * `step` - The multiple, more than nought.
///
/// # Returns
///
/// The multiple.
fn up_to(n: u64, step: u64) -> u64 {
    n.div_ceil(step) * step
}

/// What a vehicle running this tcspecial needs, from what it maps now:
/// the limit on locked memory, and a node thread's stack.
///
/// # Arguments
///
/// * `now` - The measurement.
///
/// # Returns
///
/// The lines of advice, each without a newline.
pub fn running_with(now: &Measurement) -> Vec<String> {
    // What it maps and the tolerance a baseline is held to, so that a
    // vehicle sized this way has room for every change a check lets by,
    // in whole MiB as LimitMEMLOCK is usually written.
    let mib = 1024 * 1024;
    let limit = up_to(now.mapped + tolerance(now.mapped), mib) / mib;
    let mut lines = vec![format!(
        "To run a vehicle with what this tcspecial maps now, {}, and the \
             contingency a baseline allows, {}: tcspecial locks everything it \
             maps, so give the vehicle's tcspecial unit LimitMEMLOCK={limit}M.",
        shown(now.mapped),
        shown(tolerance(now.mapped))
    )];
    if now.deepest_node > 0 {
        // Twice the deepest, as the default leaves over what the tests
        // reach, and never less than the least a configuration may say.
        let least = tcsprotocol::THREAD_STACK_LEAST as u64;
        let twice = up_to(2 * now.deepest_node, 16 * 1024);
        let why = if twice < least {
            "the least a configuration may give, more than twice that"
        } else {
            "twice that, which is what the default leaves"
        };
        lines.push(format!(
            "Its deepest node thread has used {} of {}: thread_stack: \
             \"{}\" is {why}.",
            shown(now.deepest_node),
            shown(now.node_stack),
            twice.max(least)
        ));
    }
    lines
}

/// What a check prints of a measurement held to its baseline.
///
/// # Arguments
///
/// * `baseline`  - The baseline.
/// * `now`       - This measurement.
/// * `file`      - The baseline's file, as it is to be named.
/// * `configure` - The configuration's file, as it is to be named.
/// * `accept`    - The command that accepts this measurement as the
///                 baseline, as it is to be given.
///
/// # Returns
///
/// The report, and whether anything grew: nothing where nothing moved past
/// its tolerance; a note where something shrank only.
pub fn report(
    baseline: &Baseline,
    now: &Measurement,
    file: &str,
    configure: &str,
    accept: &str,
) -> (String, bool) {
    let changes = changes(&baseline.measured, now);
    if changes.is_empty() {
        return (String::new(), false);
    }
    let grew = changes.iter().any(Change::grew);
    let build = &baseline.build;
    let mut text = if grew {
        format!(
            "warning: tcspecial running {configure} ({}, {}) maps more than its \
             baseline, {file}:\n",
            build.name(),
            build.target
        )
    } else {
        format!(
            "note: tcspecial running {configure} ({}, {}) maps less than its \
             baseline, {file}; accept the smaller figures to hold later builds \
             to them:\n",
            build.name(),
            build.target
        )
    };
    for change in &changes {
        text.push_str(&change.line());
        text.push('\n');
    }
    if baseline.build.rustc != crate::Build::this("default").rustc {
        text.push_str(&format!(
            "  The baseline was measured with {}, and this with {}: a new \
             compiler moves the code.\n",
            baseline.build.rustc,
            crate::Build::this("default").rustc
        ));
    }
    if grew {
        text.push_str(&format!(
            "What to do:\n\
             1. If the growth is not meant, find it: the lines above say which \
             part grew, and a \"built\" line which node. `git log -- {file}` \
             gives the commit the baseline was accepted in, and what has \
             changed since is where to look.\n\
             2. If it is meant, accept it: `{accept}` \
             writes the baseline again and prints the git commands that \
             commit and push it. A baseline that is not pushed holds no one \
             else's build to it.\n"
        ));
        for (n, line) in running_with(now).into_iter().enumerate() {
            text.push_str(&format!("{}. {line}\n", n + 3));
        }
    }
    (text, grew)
}

/// Every figure of a measurement beside its baseline's, for a person to
/// review before accepting it: the figure, both sizes, the difference, and
/// a mark where it is past its tolerance.
///
/// # Arguments
///
/// * `was` - The baseline's measurement, or `None` where there is none.
/// * `now` - This one.
///
/// # Returns
///
/// The table, a line for each figure.
pub fn review(was: Option<&Measurement>, now: &Measurement) -> String {
    let after = figures(now);
    let before = was.map(figures).unwrap_or_default();
    let mut names: Vec<&String> = before.iter().map(|(n, _)| n).collect();
    for (n, _) in &after {
        if !names.contains(&n) {
            names.push(n);
        }
    }
    let of = |all: &[(String, u64)], name: &str| {
        all.iter().find(|(n, _)| n == name).map(|(_, b)| *b)
    };
    let mut text = format!(
        "  {:<28} {:>10}    {:>10}  {:>10}\n",
        "", "baseline", "now", "change"
    );
    for name in names {
        let then = of(&before, name);
        let now = of(&after, name).unwrap_or(0);
        let (then_shown, change, mark) = match then {
            None => ("-".to_string(), "new".to_string(), ' '),
            Some(then) => {
                let by = now.abs_diff(then);
                let sign = if now >= then { '+' } else { '-' };
                let past = by > tolerance(then);
                (
                    shown(then),
                    format!("{sign}{}", shown(by)),
                    if past { '*' } else { ' ' },
                )
            }
        };
        text.push_str(&format!(
            "{mark} {name:<28} {then_shown:>10} -> {:>10}  {change:>10}\n",
            shown(now)
        ));
    }
    text
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::baseline::Baseline;
    use crate::Build;

    /// A measurement of a part list, a mapped total and one node.
    ///
    /// # Arguments
    ///
    /// * `heap`  - The heap in use, which what is mapped grows with.
    /// * `built` - What the one node built.
    ///
    /// # Returns
    ///
    /// The measurement.
    fn measured(heap: u64, built: u64) -> Measurement {
        Measurement {
            mapped: 7_000_000 + heap,
            parts: vec![
                ("code".into(), 3_000_000),
                ("heap-in-use".into(), heap),
            ],
            built: vec![("node pinger".into(), built)],
            deepest_node: 9_000,
            node_stack: 65_536,
        }
    }

    /// The tolerance is 2%, but never less than 32 KiB.
    #[test]
    fn the_tolerance_is_two_percent_or_32_kib() {
        assert_eq!(tolerance(0), LEAST);
        assert_eq!(tolerance(1_000_000), LEAST);
        assert_eq!(tolerance(10_000_000), 200_000);
    }

    /// Only what moved by more than its tolerance is a change: a heap that
    /// grew 40 KiB past a 1 MB baseline is, a node 10 KiB bigger is not,
    /// and what is mapped, which grew by the same 40 KiB of 7 MB, is not.
    #[test]
    fn only_what_moved_past_its_tolerance_is_told() {
        let was = measured(1_000_000, 100_000);
        let now = measured(1_040_960, 110_240);
        let c = changes(&was, &now);
        assert_eq!(c.len(), 1, "{c:?}");
        assert_eq!(c[0].what, "heap-in-use");
        assert!(c[0].grew());
        assert!(changes(&was, &was).is_empty());
    }

    /// A node only one of the two has is held to nought: one new and big
    /// is growth, one gone is shrinkage.
    #[test]
    fn a_node_new_or_gone_is_held_to_nought() {
        let was = measured(1_000_000, 100_000);
        let mut now = was.clone();
        now.built = vec![("node pinger2".into(), 100_000)];
        let c = changes(&was, &now);
        let what: Vec<_> =
            c.iter().map(|c| (c.what.as_str(), c.grew())).collect();
        assert_eq!(
            what,
            [("built node pinger", false), ("built node pinger2", true)]
        );
    }

    /// A review shows every figure, marking those past their tolerance,
    /// and a figure the baseline has not got as new.
    #[test]
    fn a_review_shows_every_figure_and_marks_the_changes() {
        let was = measured(1_000_000, 100_000);
        let mut now = measured(2_000_000, 100_000);
        now.built.push(("node pinger2".into(), 4096));
        let text = review(Some(&was), &now);
        let line = |what: &str| {
            text.lines()
                .find(|l| l[2..].starts_with(what))
                .unwrap_or_else(|| panic!("{what}: {text}"))
                .to_string()
        };
        assert!(line("heap-in-use").starts_with('*'), "{text}");
        assert!(line("code").starts_with(' '), "{text}");
        assert!(line("built node pinger2").ends_with("new"), "{text}");
        let first = review(None, &now);
        assert!(first.lines().skip(1).all(|l| l.ends_with("new")), "{first}");
    }

    /// Growth is a warning with what to do, the limit to lock at among it:
    /// what is mapped and its tolerance, rounded up to whole MiB.
    /// Shrinkage alone is a note, and no change is nothing at all.
    #[test]
    fn growth_is_warned_of_with_what_to_do() {
        let build = Build::this("default");
        let baseline = Baseline {
            example: "ping".into(),
            build,
            measured: measured(1_000_000, 100_000),
        };
        let now = measured(2_000_000, 100_000);
        let (text, grew) = report(
            &baseline,
            &now,
            "b.yaml",
            "ping.ytcs",
            "tcs-memory accept ping.ytcs",
        );
        assert!(grew);
        assert!(text.starts_with("warning: "), "{text}");
        assert!(text.contains("tcs-memory accept ping.ytcs"), "{text}");
        assert!(text.contains("git log -- b.yaml"), "{text}");
        // 9 000 000 and its 180 000 are 8.8 MiB: 9 whole MiB.
        assert!(text.contains("LimitMEMLOCK=9M"), "{text}");
        // Twice the deepest node thread, 9 000, is 18 000: 32 KiB rounded
        // up to 16 KiB, which is also the least a configuration may give.
        assert!(text.contains("\"32768\" is twice that"), "{text}");
        let mut shallow = now.clone();
        shallow.deepest_node = 5_000;
        let (text, _) = report(&baseline, &shallow, "b", "c", "a");
        assert!(text.contains("\"32768\" is the least"), "{text}");
        let mut deep = now.clone();
        deep.deepest_node = 20_000;
        let (text, _) = report(&baseline, &deep, "b", "c", "a");
        assert!(text.contains("\"49152\" is twice that"), "{text}");

        let (text, grew) =
            report(&baseline, &measured(500_000, 100_000), "b", "c", "a");
        assert!(!grew);
        assert!(text.starts_with("note: "), "{text}");
        assert!(!text.contains("What to do"), "{text}");

        let (text, grew) = report(&baseline, &baseline.measured, "b", "c", "a");
        assert!(!grew && text.is_empty());
    }
}
