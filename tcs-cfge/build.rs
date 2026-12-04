/// Compiles `ui/main.slint` into the editor, with debug info, and gives the
/// editor the release's version, for Help > About.
///
/// # Panics
///
/// If the Slint file does not compile, or the workspace's Cargo.toml does
/// not state the release's version.
fn main() {
    // The release's version, which the workspace states once, under
    // [workspace.metadata.tcs], and every package is made with: not this
    // crate's own, which cargo wants and nobody is told.
    println!("cargo:rerun-if-changed=../Cargo.toml");
    let workspace = std::fs::read_to_string("../Cargo.toml")
        .expect("the workspace's Cargo.toml");
    println!("cargo:rustc-env=TCS_VERSION={}", release_of(&workspace));

    // With debug info the compiled window keeps the names of its elements,
    // which is how the layout tests find them: they open the window headlessly
    // through Slint's testing backend and measure where things landed. Without
    // it the searches find nothing, so this is not a thing to turn off to save
    // a few bytes.
    slint_build::compile_with_config(
        "ui/main.slint",
        slint_build::CompilerConfiguration::new().with_debug_info(true),
    )
    .unwrap();
}

/// The release's version, as the workspace's Cargo.toml states it.
///
/// # Arguments
///
/// * `workspace` - The file's text.
///
/// # Returns
///
/// The version, as written between its quotes.
///
/// # Panics
///
/// Where `[workspace.metadata.tcs]` states no `version`.
fn release_of(workspace: &str) -> String {
    let mut inside = false;
    for line in workspace.lines() {
        let line = line.trim();
        if line.starts_with('[') {
            inside = line == "[workspace.metadata.tcs]";
            continue;
        }
        if let (true, Some(said)) = (inside, line.strip_prefix("version")) {
            if let Some(value) = said.trim_start().strip_prefix('=') {
                return value.trim().trim_matches('"').to_string();
            }
        }
    }
    panic!(
        "the workspace's Cargo.toml states no [workspace.metadata.tcs] version"
    );
}
