//! The beacon, in this window.
//!
//! What a beacon is, how stale the last one is and what its number says about
//! the ones before it are not this program's business: they are the same for
//! any ground station, and they live in [`tcsmoc::beacon`]. What a panel
//! showing them looks like is `tcs-ui`, whose markup this window imports.
//!
//! What is left here is this window's own: a thread to run the loop on, the
//! window to put the answers in, the question to ask the operator when the
//! beacons announce a configuration this MOC did not read, the contact flag
//! the panels act on, handing each beacon to the window's commands, and
//! keeping the window's match with the vehicle, which tcsmoc decides.
//!
//! It used to be the whole of it -- the socket, the digest comparison, the
//! sequence counting, the colours and the blink schedule, in one file with
//! the window. The `beacon` example is what divided it: a second ground
//! station showing the same panel would otherwise have been a second copy of
//! all of that, free to drift from this one in what it said about the same
//! spacecraft.

use tcsos::sync::{Arc, Mutex};
use tcsos::thread;

use slint::{SharedString, Weak};

use tcs_ui::Shown;
use tcsmoc::beacon::{Arrived, Beacons, Contact};
use tcsmoc::matched::Matched;

use crate::MainWindow;

/// Asks the operator, with a heading saying what differs and the remark
/// that names both sides, whether to continue anyway.
pub type Ask = Arc<dyn Fn(&'static str, String) + Send + Sync>;

/// What to do when contact with the spacecraft changes.
///
/// Called from the beacon thread, once, on the pass where contact changes --
/// see [`contact_lost`] and [`contact_made`] -- and not on the passes after
/// it, which are the same state going on. What it does with the window is
/// its own business, and it has to take that to the window's thread itself.
pub type OnContact = Arc<dyn Fn() + Send + Sync>;

/// What the beacons decide and the rest of the window reads: whether the
/// spacecraft is being heard from, which the panels act on, each beacon
/// that arrives, which the commands wait on, and whether the window is
/// matched with the vehicle, which its commands and its data wait on.
pub struct Decided {
    pub contact: Arc<Mutex<Contact>>,
    /// Given, for each beacon that arrives, whether it says tcspecial has
    /// started again: what ends the window's wait after an Initiate
    /// restart.
    pub heard: Option<OnBeacon>,
    /// Whether the window is matched with the vehicle, which every pass is
    /// handed to.
    pub matched: Matched,
}

/// What to do with each beacon that arrives: whether it says tcspecial has
/// started again. Called from the beacon thread, as [`OnContact`] is.
pub type OnBeacon = Arc<dyn Fn(bool) + Send + Sync>;

/// What to do as contact is made: given whether the pass that made it heard
/// a start of tcspecial. Called from the beacon thread, as [`OnContact`] is.
pub type OnMade = Arc<dyn Fn(bool) + Send + Sync>;

/// What the window does as contact is lost and as it is made, and as the
/// window becomes matched for commanding.
#[derive(Clone, Default)]
pub struct Contacts {
    /// As contact is lost: every node's status goes stale.
    pub lost: Option<OnContact>,
    /// As contact is made, on the first beacon and at the end of an outage:
    /// the spacecraft is owed a question about what each node is doing.
    pub made: Option<OnMade>,
    /// As the window becomes matched for commanding, which is when a
    /// question owed since contact was made can first be asked.
    pub commanding: Option<OnContact>,
    /// As the beacons' status flag says to ask the vehicle's status while
    /// the window is matched for commanding: on the pass where both first
    /// hold, which [`status_owed`] says.
    pub status: Option<OnContact>,
}

/// Whether a pass that reads `now` is the one where contact was lost, the
/// pass before it having read `was`.
///
/// Only a contact that was made can be lost. Before the first beacon the
/// ground has never heard from the spacecraft, so there is nothing for a
/// node's status to have gone stale from.
pub fn contact_lost(was: Contact, now: Contact) -> bool {
    was == Contact::Made && now == Contact::Lost
}

/// Whether a pass that reads `now` is the one where contact was made: the
/// first beacon, or the first after an outage.
pub fn contact_made(was: Contact, now: Contact) -> bool {
    was == Contact::Lost && now == Contact::Made
}

/// Whether a pass is the one where QUERY_STATUS is first owed: the window is
/// matched for commanding and the last beacon's status flag says to ask, and
/// on the pass before it they did not both hold.
///
/// Once, as it begins, rather than on every beacon while the flag stays set:
/// the flag says something is wrong, and stays set for as long as it is, so
/// asking on every beacon would only ask the same question again. Losing
/// the match, or the flag going clear, ends it, and the next time both hold
/// it is asked again.
///
/// # Arguments
///
/// * `was` - Whether both held on the pass before.
/// * `now` - Whether both hold on this pass.
///
/// # Returns
///
/// `true` on the pass where QUERY_STATUS is to be sent.
pub fn status_owed(was: bool, now: bool) -> bool {
    !was && now
}

/// That this window's beacons are being watched.
///
/// It holds nothing. The thread owns the socket and what it has heard, and the
/// contact flag belongs to the caller, which hands it in so that the rest of
/// the window can read it. What this is for is saying whether the watch
/// started at all: a window holding none has nowhere beacons arrive, which
/// is a ground station that will never hear one.
pub struct BeaconReceive;

impl BeaconReceive {
    /// Starts watching, on a thread of its own.
    ///
    /// The watch is opened by the caller, with `tcsmoc::beacon::open`, so
    /// that a ground station that cannot bind where beacons arrive says so
    /// with the rest of what it found at startup, rather than leaving it to
    /// look like a spacecraft that is not beaconing.
    ///
    /// # Arguments
    ///
    /// * `ui_weak`  - The window each pass's reading and the hold are shown
    ///                in.
    /// * `beacons`  - The watch: where the beacons arrive, how often they
    ///                are expected, and the digest each is compared with.
    /// * `decided`  - The contact flag each pass writes and the hold each
    ///                beacon is handed to.
    /// * `ask`      - Asks the operator whether to continue when the beacons
    ///                announce a configuration that differs; `None` only
    ///                says so on the console.
    /// * `contacts` - What to do as contact is lost and as it is made.
    ///
    /// # Returns
    ///
    /// The watch, running.
    pub fn new(
        ui_weak: Weak<MainWindow>,
        mut beacons: Beacons,
        decided: Decided,
        ask: Option<Ask>,
        contacts: Contacts,
    ) -> BeaconReceive {
        let Decided {
            contact,
            heard,
            matched,
        } = decided;

        let held = contact.clone();
        // Whether the window was matched for commanding with the status
        // flag set, on the pass before: see [`status_owed`].
        let mut was_owed = false;
        thread::spawn(move || loop {
            let pass = beacons.pass();

            // Every pass to the window's match, which a beacon begins and
            // ends, and a beacon going overdue ends.
            let was_commanding = matched.for_commanding();
            matched.heard(pass);
            let now_commanding = matched.for_commanding();

            // Every beacon to the window's commands, whose wait after an
            // Initiate restart only a beacon ends.
            if let (Arrived::Beacon, Some(heard)) =
                (&pass.arrived, heard.as_ref())
            {
                heard(pass.restarted);
            }

            // Said on the console: a configuration that differs, beacons that
            // did not arrive, a spacecraft that has restarted. The window has
            // room for what arrived, and these are about what did not.
            for remark in pass.remarks.iter().chain(&pass.warnings) {
                eprintln!("{remark}");
            }
            // The one remark an operator must not be left to find in a
            // terminal: tcspecial disagreeing with this station, about the
            // configuration, what it worked out of it or the interface.
            // Asked as it begins, which is the pass whose remarks say it. It
            // is asked from this thread, so it takes the question to the
            // window itself.
            if let (Some(ask), Some(mismatch)) = (&ask, pass.mismatch) {
                let said = mismatch.said();
                if pass.remarks.contains(&said) {
                    ask(mismatch.heading(), said);
                }
            }

            // The panels' half of the same reading, left where the poller can
            // read it. Every pass, not only the ones that received something:
            // contact is lost by nothing arriving, which is what the passes
            // that time out are.
            let was = match held.lock() {
                Ok(mut contact) => {
                    std::mem::replace(&mut *contact, pass.contact)
                }
                Err(_) => pass.contact,
            };
            // And what the nodes do about a change, once, as it happens. A
            // loss: every status a panel shows is what the spacecraft said
            // while it was being heard from, and none of it can be taken as
            // true now. Contact made: the spacecraft is owed a question
            // about its nodes. A match for commanding that begins on this
            // pass is when that question can first go: the clear beacon that
            // follows a CONNECT may arrive after the CONNECT's answer, and
            // nothing could be asked until it had.
            if contact_lost(was, pass.contact) {
                if let Some(lost) = &contacts.lost {
                    lost();
                }
            } else if contact_made(was, pass.contact) {
                if let Some(made) = &contacts.made {
                    made(pass.restarted);
                }
            }
            if !was_commanding && now_commanding {
                if let Some(commanding) = &contacts.commanding {
                    commanding();
                }
            }
            // The vehicle's status, asked once each time it is owed.
            let now_owed = now_commanding && pass.ask_status;
            if status_owed(was_owed, now_owed) {
                if let Some(status) = &contacts.status {
                    status();
                }
            }
            was_owed = now_owed;

            let shown = Shown::of(pass);
            // Copied, and made words on the window's thread: the pop-ups
            // name it beside this station's checksum.
            let theirs = pass.digest;
            let ui_weak = ui_weak.clone();
            let _ = slint::invoke_from_event_loop(move || {
                if let Some(ui) = ui_weak.upgrade() {
                    show_beacon(&ui, &shown);
                    ui.set_beacon_checksum(SharedString::from(
                        theirs.map(|d| d.to_string()).unwrap_or_default(),
                    ));
                }
            });
        });

        BeaconReceive
    }
}

/// Put the beacon's state in the window: the indicator's colour, when the
/// last beacon arrived, and what it said.
///
/// All three at once, from the one reading of what the last beacon was: a
/// colour that said beacons were arriving beside a time that said none had
/// would be two answers to one question.
///
/// # Arguments
///
/// * `ui`    - The window.
/// * `shown` - What the panel is to show.
pub(crate) fn show_beacon(ui: &MainWindow, shown: &Shown) {
    ui.set_indicator_color(shown.indicator);
    ui.set_beacon_restart(SharedString::from(shown.restart));
    ui.set_beacon_last_recv(SharedString::from(shown.received.clone()));
    ui.set_beacon_last_msg(SharedString::from(shown.message.clone()));
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Contact is lost on the one pass where it goes from made to lost: not
    /// before the first beacon, when it was never made, and not on the passes
    /// after, which are the same loss going on.
    #[test]
    fn contact_is_lost_once_and_only_after_it_was_made() {
        assert!(contact_lost(Contact::Made, Contact::Lost));
        assert!(!contact_lost(Contact::Lost, Contact::Lost));
        assert!(!contact_lost(Contact::Made, Contact::Made));
        assert!(!contact_lost(Contact::Lost, Contact::Made));
    }

    /// Contact is made on the first beacon and on the first after an
    /// outage, and on no pass while it simply holds.
    #[test]
    fn contact_is_made_once_on_each_return() {
        assert!(contact_made(Contact::Lost, Contact::Made));
        assert!(!contact_made(Contact::Made, Contact::Made));
        assert!(!contact_made(Contact::Lost, Contact::Lost));
        assert!(!contact_made(Contact::Made, Contact::Lost));
    }

    /// QUERY_STATUS is owed once as the flag and the match first both hold,
    /// not on each beacon after, and again once both hold after either
    /// ended.
    #[test]
    fn the_status_is_asked_once_each_time_it_is_owed() {
        assert!(status_owed(false, true));
        assert!(!status_owed(true, true));
        assert!(!status_owed(true, false));
        assert!(!status_owed(false, false));
    }
}
