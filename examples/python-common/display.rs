//! An X display of a test's own, for the Python suites whose tests open
//! Tk windows: a Xephyr, started for the suite and ended with it, so that
//! no window a test opens lands on the desktop of the person running the
//! tests, and no test needs a display someone started beforehand.
//!
//! Xephyr picks a display number no other server has (`-displayfd`), so
//! suites that run at once each have their own, and says the number only
//! once it takes connections, so nothing waits for it to come up.

use std::io::{BufRead, BufReader};
use std::process::{Child, ChildStdout, Command, Stdio};

/// A Xephyr this process started, ended when this is dropped.
pub struct Display {
    /// The server, while it runs; `None` where none could be started.
    server: Option<Child>,
    /// Its name, such as `:3`, to give a program as `DISPLAY`; `None`
    /// where no server could be started.
    name: Option<String>,
    /// Where the server said its number, kept open while it runs so that
    /// nothing it writes there later finds the pipe closed.
    _said: Option<BufReader<ChildStdout>>,
}

impl Display {
    /// Starts a Xephyr on a free display, in a window on the display this
    /// process has.
    ///
    /// # Returns
    ///
    /// The display. Where Xephyr is not installed or has no display to
    /// open its window on, it has no name, and the tests that need a
    /// display skip themselves, as they say.
    pub fn start() -> Display {
        let mut command = Command::new("Xephyr");
        command
            .args(["-displayfd", "1", "-screen", "1280x1024"])
            .args(["-nolisten", "tcp"])
            // Xephyr is an X program: on a Wayland desktop it opens its
            // window through Xwayland's DISPLAY.
            .env_remove("WAYLAND_DISPLAY")
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::null());
        // A test killed outright drops nothing, so the server is also told
        // to end with the thread that started it.
        tcsos::child::dies_with_parent(
            &mut command,
            tcsos::child::Ending::Terminate,
            "the test that started Xephyr ended first",
        );
        let Ok(mut server) = command.spawn() else {
            return Display::none();
        };
        let mut number = String::new();
        let mut said = server.stdout.take().map(BufReader::new);
        let read = said.as_mut().map(|out| out.read_line(&mut number));
        let number = number.trim();
        if !matches!(read, Some(Ok(n)) if n > 0) || number.is_empty() {
            // It ended without a display: there was none to open on.
            let _ = server.kill();
            let _ = server.wait();
            return Display::none();
        }
        Display {
            name: Some(format!(":{number}")),
            server: Some(server),
            _said: said,
        }
    }

    /// No display: what the tests have where Xephyr could not start.
    ///
    /// # Returns
    ///
    /// A display with no server and no name.
    fn none() -> Display {
        Display {
            server: None,
            name: None,
            _said: None,
        }
    }

    /// The display's name, to give a program as `DISPLAY`.
    ///
    /// # Returns
    ///
    /// The name, such as `:3`; `None` where no server could be started.
    pub fn name(&self) -> Option<&str> {
        self.name.as_deref()
    }

    /// Has a command run on this display and on no other: never on the
    /// desktop's own, X or Wayland.
    ///
    /// # Arguments
    ///
    /// * `command` - The command, not yet spawned.
    pub fn give(&self, command: &mut Command) {
        command.env_remove("WAYLAND_DISPLAY");
        match &self.name {
            Some(name) => command.env("DISPLAY", name),
            None => command.env_remove("DISPLAY"),
        };
    }
}

impl Drop for Display {
    /// Ends the server and waits for it, so that none is left behind.
    fn drop(&mut self) {
        if let Some(server) = &mut self.server {
            let _ = server.kill();
            let _ = server.wait();
        }
    }
}
