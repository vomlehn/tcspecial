/// Compiles the start-up window's Slint markup, `startup.slint` beside
/// tcs-verify, whose report it shows: see `src/startup.rs`.
///
/// # Panics
///
/// If the markup does not compile.
fn main() {
    slint_build::compile("../tcs-verify/ui/startup.slint").unwrap();
}
