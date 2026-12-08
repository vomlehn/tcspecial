//! Finding a program tcspecial runs: beside tcspecial's own executable,
//! where a build puts them all, a package installs them, and tcs-moc finds
//! tcspecial. segsend and tcsload are found this way.

use std::path::{Path, PathBuf};

/// Why a program cannot be run from beside tcspecial.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Unusable {
    /// Whether it is there, as a file, and only may not be run.
    pub there: bool,
    /// What is wrong, in the user's terms, with how to put it right.
    pub why: String,
}

impl From<Unusable> for String {
    fn from(unusable: Unusable) -> String {
        unusable.why
    }
}

impl std::fmt::Display for Unusable {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.why)
    }
}

/// Finds the program `name` beside tcspecial's own executable.
///
/// # Arguments
///
/// * `name` - The program's file name.
/// * `fix`  - How to put it right where it is not there or not a program,
///            in the user's terms.
///
/// # Returns
///
/// The program's path.
///
/// # Errors
///
/// What is wrong, said in the user's terms with `fix`, where this program's
/// own path cannot be found or `name` is not a program this process may
/// run, and whether it is there.
pub fn program(name: &str, fix: &str) -> Result<PathBuf, Unusable> {
    let here = tcsos::env::current_exe().map_err(|e| Unusable {
        there: false,
        why: format!("where tcspecial is cannot be found, to find {name}: {e}"),
    })?;
    let program = here.with_file_name(name);
    usable(&program, fix)?;
    Ok(program)
}

/// Checks that `program` is a file this process may run.
///
/// # Arguments
///
/// * `program` - The program's path.
/// * `fix`     - How to put it right, as for [`program`].
///
/// # Returns
///
/// Nothing, where it may be run.
///
/// # Errors
///
/// What is wrong, said in the user's terms with how to put it right, where
/// `program` is not there, is not a file or is not executable by this
/// user.
pub fn usable(program: &Path, fix: &str) -> Result<(), Unusable> {
    let missing = |why: String| Unusable { there: false, why };
    match tcsos::fs::metadata(program) {
        Ok(found) if found.is_file() => {}
        Ok(_) => {
            return Err(missing(format!(
                "{} is not a program: {fix}",
                program.display()
            )))
        }
        Err(_) => {
            return Err(missing(format!(
                "{} is not there: {fix}",
                program.display()
            )))
        }
    }
    if !tcsos::fs::may_run(program) {
        return Err(Unusable {
            there: true,
            why: format!(
                "{} cannot be run by this user: make it executable, or {fix}",
                program.display()
            ),
        });
    }
    Ok(())
}
