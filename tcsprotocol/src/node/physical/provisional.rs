//! Whether the experimental and provisional parts of the physical model may
//! be used: the vehicle in its surroundings, in `docs/tcs-sim-design.rst`.
//!
//! They are refused unless the program reading the file was given
//! [`FLAG`]: asking for it is how a user says they have read that section,
//! and know that relying on these parts is relying on something that may
//! change or become unsupported. A program that takes the flag calls
//! [`allow`] once, as it starts, before it reads a simulator file.
//!
//! # Why a setting of the process
//!
//! What the flag allows is asked where a world is read, deep inside every
//! reader of a simulator file -- tcs-sim, tcs-verify, tcs-cfge, tcs-moc,
//! and the libraries they share -- and carrying it through each would be a
//! parameter on a dozen functions that mean nothing by it. It is one flag a
//! program is given once, for everything it reads, so it is held as one: an
//! atomic, which every thread may read and which is set before any reads it.
//!
//! A test cannot set the process's flag without setting it for every other
//! test running beside it, so a test allows them for its own thread alone:
//! see [`allow_on_this_thread`].

use std::cell::Cell;
use std::ffi::OsStr;

use tcsos::sync::atomic::{AtomicBool, Ordering};

/// The flag a program is given to allow them.
pub const FLAG: &str = "--provisional-physical";

/// Where they are described, for a refusal to point at.
pub const SECTION: &str = "\"The vehicle in its surroundings\" in \
    docs/tcs-sim-design.html";

/// Where feedback on them is sent.
pub const FEEDBACK: &str = "https://github.com/vomlehn/tcspecial/issues";

/// The shipped examples that use them, by their directory under
/// `examples/`: the one place that says so. A shipped example may use them,
/// but only where it is listed here and its files and "Examples that use
/// provisional features" in `examples/README.md` say so; what reads every
/// example -- the tests that check them, and the Makefile's runs of them --
/// gives [`FLAG`], or allows them on its thread, for these and no others,
/// so that one using them unlisted is refused as a user's file would be. A
/// test holds this to the examples' simulator files.
pub const EXAMPLES: &[&str] = &["orbit"];

/// Whether a file is one of the [`EXAMPLES`]' own: what something reading
/// every example asks before it allows them.
///
/// # Arguments
///
/// * `path` - A file under `examples/`, such as
///            `examples/orbit/orbit-sim.yaml`.
///
/// # Returns
///
/// Whether the directory it is in is one of the [`EXAMPLES`].
pub fn is_example<P: AsRef<std::path::Path>>(path: P) -> bool {
    path.as_ref()
        .parent()
        .and_then(|dir| dir.file_name())
        .and_then(|name| name.to_str())
        .is_some_and(|name| EXAMPLES.contains(&name))
}

/// Does something with an example's files, its thread allowing them while
/// it does only where the example is one of the [`EXAMPLES`]: how a test
/// that reads every example gives each what a run of it would be given,
/// and no more, the thread's own answer restored afterwards, so that an
/// example after a listed one is not allowed them by its turn.
///
/// # Arguments
///
/// * `path` - One of the example's files, as for [`is_example`].
/// * `work` - What to do.
///
/// # Returns
///
/// What it gave.
pub fn for_example<P: AsRef<std::path::Path>, T>(
    path: P,
    work: impl FnOnce() -> T,
) -> T {
    let was = ALLOWED_HERE.with(|here| here.replace(is_example(path)));
    let done = work();
    ALLOWED_HERE.with(|here| here.set(was));
    done
}

/// Whether the program was given [`FLAG`].
static ALLOWED: AtomicBool = AtomicBool::new(false);

thread_local! {
    /// Whether a test has allowed them on its own thread.
    static ALLOWED_HERE: Cell<bool> = const { Cell::new(false) };
}

/// Allows them for the whole program, as its [`FLAG`] does.
pub fn allow() {
    ALLOWED.store(true, Ordering::SeqCst);
}

/// Takes [`FLAG`] out of a program's command line, and allows them where
/// it is there: the one reading of the flag, for every program that takes
/// it.
///
/// # Arguments
///
/// * `args` - The command line's words.
///
/// # Returns
///
/// The words left, in their order.
pub fn take<S: AsRef<OsStr>>(args: Vec<S>) -> Vec<S> {
    let (given, rest) = taken(args);
    if given {
        allow();
    }
    rest
}

/// Finds [`FLAG`] in a command line, and takes it out, allowing nothing:
/// [`take`]'s reading, which a test can ask without allowing them for every
/// test beside it.
///
/// # Arguments
///
/// * `args` - The command line's words.
///
/// # Returns
///
/// Whether it was there, and the words left, in their order.
fn taken<S: AsRef<OsStr>>(args: Vec<S>) -> (bool, Vec<S>) {
    let (given, rest): (Vec<S>, Vec<S>) =
        args.into_iter().partition(|arg| arg.as_ref() == FLAG);
    (!given.is_empty(), rest)
}

/// Allows them on this thread alone, for a test, leaving every other
/// thread's answer as the program's.
pub fn allow_on_this_thread() {
    ALLOWED_HERE.with(|here| here.set(true));
}

/// Whether they may be used.
///
/// # Returns
///
/// Whether the program was given [`FLAG`], or a test allowed them on this
/// thread.
pub fn allowed() -> bool {
    ALLOWED.load(Ordering::SeqCst) || ALLOWED_HERE.with(Cell::get)
}

/// What a file using one of them is told where they are not allowed.
///
/// # Arguments
///
/// * `what` - What it uses, in words: `a thermal_link`, `distance`.
///
/// # Returns
///
/// The refusal.
pub fn refused(what: &str) -> String {
    format!(
        "{what} is experimental and provisional: it may change or become \
         unsupported. Read {SECTION}, then give {FLAG} to use it"
    )
}

/// How [`notice`] begins: how a test that reads a listed example knows the
/// warning it expects there, and nowhere else.
pub const NOTICE_BEGINS: &str = "this simulator file uses experimental and \
    provisional parts of the physical model";

/// What a program says once, where a file it reads uses them and they are
/// allowed.
///
/// # Arguments
///
/// * `used` - What the file uses, each in words.
///
/// # Returns
///
/// The words, or `None` where it uses none of them.
pub fn notice(used: &[String]) -> Option<String> {
    (!used.is_empty()).then(|| {
        format!(
            "{NOTICE_BEGINS}, which may change or become unsupported: {}. \
             Feedback is wanted, at {FEEDBACK}",
            used.join(", ")
        )
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A thread allowed by a test is allowed, and one beside it is not.
    #[test]
    fn a_test_allows_them_on_its_own_thread_alone() {
        let other = std::thread::spawn(allowed);
        allow_on_this_thread();
        assert!(allowed());
        assert!(!other.join().expect("the other thread"));
    }

    /// The examples listed are those whose simulator files use them, and
    /// no others: a shipped example that starts using them unlisted, or
    /// stops, fails here.
    #[test]
    fn the_examples_listed_are_those_that_use_them() {
        allow_on_this_thread();
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../examples");
        let mut using = Vec::new();
        for entry in std::fs::read_dir(&root).expect("the examples") {
            let dir = entry.expect("an entry").path();
            let Some(name) = dir.file_name().and_then(|n| n.to_str()) else {
                continue;
            };
            let sim = dir.join(format!("{name}-sim.yaml"));
            let Ok(file) = crate::sim_config::SimConfigFile::load(&sim) else {
                continue;
            };
            let world = file.world.as_ref().map(|w| w.provisional());
            if world.is_some_and(|w| !w.is_empty())
                || !file.provisional().is_empty()
            {
                using.push(name.to_string());
            }
            assert_eq!(is_example(&sim), EXAMPLES.contains(&name), "{name}");
        }
        using.sort();
        let mut listed: Vec<String> =
            EXAMPLES.iter().map(|e| e.to_string()).collect();
        listed.sort();
        assert_eq!(using, listed);
    }

    /// An example listed is allowed them while its work is done, one not
    /// listed is not, and the thread is as it was afterwards.
    #[test]
    fn an_example_is_allowed_them_only_while_its_work_is_done() {
        let listed = "examples/orbit/orbit-sim.yaml";
        let other = "examples/battery/battery-sim.yaml";
        assert!(!allowed());
        assert!(for_example(listed, allowed));
        assert!(!allowed(), "restored");
        assert!(!for_example(other, allowed));
        allow_on_this_thread();
        assert!(!for_example(other, allowed), "not by the thread's");
        assert!(allowed(), "restored");
    }

    /// The Makefile's list and tcsx's, which give the flag for each
    /// example on them, are this list.
    #[test]
    fn the_makefile_and_tcsx_list_the_same_examples() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
        for (file, starts) in [
            ("Makefile", "PROVISIONAL_EXAMPLES = "),
            ("examples/tcsx", "PROVISIONAL=\""),
        ] {
            let text = std::fs::read_to_string(root.join(file)).expect(file);
            let line = text
                .lines()
                .find_map(|line| line.strip_prefix(starts))
                .unwrap_or_else(|| panic!("{file} states its list"));
            let mut said: Vec<&str> =
                line.trim_end_matches('"').split_whitespace().collect();
            said.sort_unstable();
            let mut listed = EXAMPLES.to_vec();
            listed.sort_unstable();
            assert_eq!(said, listed, "{file}");
        }
    }

    /// The flag is taken out wherever it is, and the rest left in order.
    #[test]
    fn the_flag_is_taken_out() {
        assert_eq!(taken(vec!["a", "b"]), (false, vec!["a", "b"]));
        assert_eq!(taken(vec!["a", FLAG, "b"]), (true, vec!["a", "b"]));
    }

    /// The refusal names what is used, the flag and where to read; the
    /// notice names what is used and where to send feedback, and is nothing
    /// where nothing is used.
    #[test]
    fn the_words_name_the_flag_and_where_to_read() {
        let said = refused("a thermal_link");
        assert!(said.contains("a thermal_link"), "{said}");
        assert!(said.contains(FLAG) && said.contains("tcs-sim-design"));
        assert_eq!(notice(&[]), None);
        let notice = notice(&["a structure".to_string()]).expect("a notice");
        assert!(notice.contains("a structure") && notice.contains(FEEDBACK));
        assert!(notice.starts_with(NOTICE_BEGINS), "{notice}");
    }
}
