//! Finding a program tcspecial runs: beside tcspecial's own executable,
//! where a build puts them all, a package installs them, and tcs-moc finds
//! tcspecial. segsend and tcsload are found this way.

use std::path::{Path, PathBuf};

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
/// run.
pub fn program(name: &str, fix: &str) -> Result<PathBuf, String> {
    let here = tcsos::env::current_exe().map_err(|e| {
        format!("where tcspecial is cannot be found, to find {name}: {e}")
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
pub fn usable(program: &Path, fix: &str) -> Result<(), String> {
    match tcsos::fs::metadata(program) {
        Ok(found) if found.is_file() => {}
        Ok(_) => {
            return Err(format!(
                "{} is not a program: {fix}",
                program.display()
            ))
        }
        Err(_) => {
            return Err(format!("{} is not there: {fix}", program.display()))
        }
    }
    if !tcsos::fs::may_run(program) {
        return Err(format!(
            "{} cannot be run by this user: make it executable, or {fix}",
            program.display()
        ));
    }
    Ok(())
}
