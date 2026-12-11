//! What the tests of TCSpecial's crates share: ports for the programs they
//! start to bind, and the C library a C or C++ program they build links
//! with (see [`tcsmoc_c_library`]).
//!
//! A test that starts tcspecial, or a ground station, writes a
//! configuration naming the ports it is to bind, and finds ports nothing
//! holds by binding port 0 and taking the one the kernel chose. The socket
//! is then let go, the port being for the program, and so it is free again:
//! the next port asked for can be the same one. A test that asks for a dozen
//! named two sockets one port about once in five hundred runs, and the
//! configuration was refused, or the second program could not bind. So
//! [`free`] remembers every port it has given in this process and never
//! gives one twice, and [`bound`] never gives a socket on one of them, so
//! that a socket a test holds does not take a port another test has been
//! given for its program.
//!
//! Within a process, that is, which is where the tests of a crate run, all
//! at once. A port the kernel chose for port 0 was also one any socket on
//! the machine bound to port 0 could be given, between [`free`] giving it
//! and the program it was for binding it -- a program the test itself had
//! started, the tests' own sockets, anything -- and then the program could
//! not bind it and the test failed, now and then, under load. So [`free`]
//! gives ports from below the kernel's ephemeral range instead, which the
//! kernel never gives for port 0: only a program asking for that very
//! number can take one, and each process starts looking at a place of its
//! own, so that two test processes at once seldom meet.
//!
//! A dev-dependency only: it is a verification tool, and nothing that flies
//! is built from it.

use std::collections::BTreeSet;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, MutexGuard};

use tcsos::net::UdpSocket;

mod c_library;

pub use c_library::tcsmoc_c_library;

/// Every port [`free`] has given in this process.
static GIVEN: Mutex<BTreeSet<u16>> = Mutex::new(BTreeSet::new());

/// The ports given so far: a test that panicked while holding them left them
/// as they were, which is still right.
///
/// # Returns
///
/// The set, locked.
fn given() -> MutexGuard<'static, BTreeSet<u16>> {
    GIVEN
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
}

/// The port a socket is bound to.
///
/// # Arguments
///
/// * `socket` - The socket.
///
/// # Returns
///
/// Its port.
///
/// # Panics
///
/// If the socket cannot say its address.
pub fn port(socket: &UdpSocket) -> u16 {
    socket.local_addr().expect("its address").port()
}

/// A UDP socket of a test's own on the loopback address, on a port nothing
/// holds and [`free`] has not given.
///
/// A port the kernel offers that [`free`] has given is held until one it
/// has not is found, so that it is not offered again meanwhile, and then let
/// go.
///
/// # Returns
///
/// The socket.
///
/// # Panics
///
/// If no port can be bound.
pub fn bound() -> UdpSocket {
    let mut passed_over = Vec::new();
    loop {
        let socket = UdpSocket::bind("127.0.0.1:0").expect("a port of its own");
        if !given().contains(&port(&socket)) {
            return socket;
        }
        passed_over.push(socket);
    }
}

/// A port nothing holds and no test in this process has been given, for a
/// program a test starts to bind, from below the kernel's ephemeral range,
/// so that no socket bound to port 0 can be given it before the program
/// binds it. Given once, never again in this process.
///
/// # Returns
///
/// The port.
///
/// # Panics
///
/// If no port can be bound.
pub fn free() -> u16 {
    let (low, high) = unchosen();
    let span = u32::from(high - low);
    // A place of this process's own to start from, so that test processes
    // running at once do not all try the same ports first.
    let start = std::process::id().wrapping_mul(7919) % span;
    let mut given = given();
    // Ports a base is counted up from -- a gateway's ground_base plus each
    // node id -- must not reach another port given, so the first choice is
    // a port at least SPACED from every one given; only when none is left
    // is a port nearer one taken.
    for spaced in [true, false] {
        // Once no spaced port is left, none will be: say so once, and look
        // no more.
        if spaced && SPACING_SPENT.load(Ordering::Relaxed) {
            continue;
        }
        for step in 0..span {
            // A stride prime to the span visits every port once, in an
            // order that spreads them, as the kernel's choices were spread.
            let port = low + ((start + step * STRIDE) % span) as u16;
            // A port given within SPACED of this one, found in the ordered
            // set without walking all of it.
            let near = given
                .range(
                    port.saturating_sub(SPACED - 1)
                        ..=port.saturating_add(SPACED - 1),
                )
                .next()
                .is_some();
            if given.contains(&port) || (spaced && near) {
                continue;
            }
            if UdpSocket::bind(("127.0.0.1", port)).is_ok() {
                given.insert(port);
                return port;
            }
        }
        if spaced {
            SPACING_SPENT.store(true, Ordering::Relaxed);
        }
    }
    panic!("no port from {low} to {high} is free to give")
}

/// Whether every port [`free`] could give spaced has been given, so that it
/// looks for none again.
static SPACING_SPENT: AtomicBool = AtomicBool::new(false);

/// How far apart [`free`] keeps the ports it gives, while it can: more than
/// a configuration counts up from a base.
const SPACED: u16 = 64;

/// The step [`free`] walks the ports with: prime, and so prime to any span
/// it does not divide.
const STRIDE: u32 = 7919;

/// The ports the kernel never chooses for a socket bound to port 0: those
/// below its ephemeral range, from 10000 up, or from 1024 where the range
/// starts lower.
///
/// # Returns
///
/// The first and one past the last, `10000` and `32768` where the range
/// cannot be read.
fn unchosen() -> (u16, u16) {
    let range =
        tcsos::fs::read_to_string("/proc/sys/net/ipv4/ip_local_port_range")
            .ok()
            .and_then(|said| {
                said.split_whitespace().next()?.parse::<u16>().ok()
            });
    let high = range.unwrap_or(32768);
    let low = if high > 11024 { 10000 } else { 1024 };
    (low, high.max(low + 1))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// No port is given twice, however many are asked for: far more than a
    /// test asks for, and enough that letting each go would have repeated
    /// one many times over.
    #[test]
    fn no_port_is_given_twice() {
        let ports: Vec<u16> = (0..3000).map(|_| free()).collect();
        let distinct: BTreeSet<u16> = ports.iter().copied().collect();
        assert_eq!(distinct.len(), ports.len());
    }

    /// A socket of a test's own is never on a port given for a program.
    #[test]
    fn a_socket_is_not_on_a_port_given() {
        let ports: BTreeSet<u16> = (0..500).map(|_| free()).collect();
        let held: Vec<UdpSocket> = (0..2000).map(|_| bound()).collect();
        assert!(held.iter().all(|socket| !ports.contains(&port(socket))));
    }
}
