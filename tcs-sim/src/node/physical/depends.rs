//! What a simulated device needs of the world to work: enough voltage at
//! what it runs from, and the mass it is at in its range. Outside either
//! it is silent, as a part browned out or too hot or cold is, and a stream
//! drops its connection; back inside, it starts again as it started the
//! run. Experimental and provisional: see "Devices the model can stop" in
//! `docs/tcs-sim-design.rst`.
//!
//! The world is looked at whenever the device looks at it, each packet
//! interval, and the crossing is not foreseen: a device's silence shows only
//! in the packets it does not send, which go only at those moments.

use tcsos::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use tcsos::sync::Arc;
use tcsos::time::Instant;

use tcsprotocol::node::physical::Place;

use super::world::World;

/// What one device needs of the world, and where it stands. Shared by the
/// device's threads, so it is held in atomics.
#[derive(Debug)]
pub struct Dependence {
    /// The world.
    world: Arc<World>,
    /// The voltage it runs from, and the least it runs on, in volts.
    supply: Option<(Place, f64)>,
    /// The temperature of the mass it is at, and its range, in kelvin.
    temperature: Option<(Place, f64, f64)>,
    /// Whether it was off when it last looked.
    off: AtomicBool,
    /// How many packets it had sent when it last came back on, which its
    /// counted faults count from, so that it starts again as it started
    /// the run.
    since: AtomicU64,
}

impl Dependence {
    /// Makes one, on until it first looks.
    ///
    /// # Arguments
    ///
    /// * `world`       - The world.
    /// * `supply`      - The voltage it runs from and the least it runs
    ///                   on, if it states them.
    /// * `temperature` - The temperature it is at and its range, if it
    ///                   states them.
    ///
    /// # Returns
    ///
    /// It.
    pub fn new(
        world: Arc<World>,
        supply: Option<(Place, f64)>,
        temperature: Option<(Place, f64, f64)>,
    ) -> Dependence {
        Dependence {
            world,
            supply,
            temperature,
            off: AtomicBool::new(false),
            since: AtomicU64::new(0),
        }
    }

    /// Looks at the world, and says whether the device works now: what
    /// it runs from at least its least, and where it is in its range. Coming
    /// back on, it counts its packets afresh from here.
    ///
    /// # Arguments
    ///
    /// * `sent` - How many packets it has sent in all.
    ///
    /// # Returns
    ///
    /// Whether it works.
    pub fn works(&self, sent: u64) -> bool {
        let now = Instant::now();
        let powered = self
            .supply
            .is_none_or(|(place, least)| self.world.read(place, now) >= least);
        let ranged = self.temperature.is_none_or(|(place, least, most)| {
            (least..=most).contains(&self.world.read(place, now))
        });
        let works = powered && ranged;
        let was_off = self.off.swap(!works, Ordering::Relaxed);
        if works && was_off {
            self.since.store(sent, Ordering::Relaxed);
        }
        works
    }

    /// Says how many packets it has sent since it last came back on, which
    /// is what its counted faults count.
    ///
    /// # Arguments
    ///
    /// * `sent` - How many it has sent in all.
    ///
    /// # Returns
    ///
    /// How many since.
    pub fn counted(&self, sent: u64) -> u64 {
        sent.saturating_sub(self.since.load(Ordering::Relaxed))
    }

    /// Counts its packets afresh, as a stream does when it hangs up.
    pub fn restart(&self) {
        self.since.store(0, Ordering::Relaxed);
    }

    /// Says whether it was off when it last looked, without looking again.
    ///
    /// # Returns
    ///
    /// True if it was.
    pub fn was_off(&self) -> bool {
        self.off.load(Ordering::Relaxed)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::node::physical::tests::world_of;

    /// A battery whose voltage falls to 18 V while its 10 A load is on,
    /// across its ohm, and is 28 V with the load shed; and a mass at 300 K.
    const MODEL: &str = "components:
  - type battery:
      - component: battery
        capacity: \"100 Ah\"
        charge: \"0.5\"
        empty: \"24 V\"
        full: \"32 V\"
        resistance: \"1 ohm\"
  - type bus:
      - component: bus
  - type load:
      - component: radio
        current: \"10 A\"
  - type thermal_mass:
      - component: box
        capacity: \"1000 J/K\"
        start: \"300 K\"
connections:
  - from: radio.current
    to: bus.demand
  - from: bus.current
    to: battery.offered
";

    /// Below its least voltage a device is off, and back above it it is on
    /// again, counting its packets afresh; with the load on from the start
    /// it starts off.
    #[test]
    fn it_works_only_with_enough_voltage() {
        tcsprotocol::node::physical::provisional::allow_on_this_thread();
        let (world, place) = world_of(MODEL);
        let shed = place("radio.shed");
        let depends = Dependence::new(
            world.clone(),
            Some((place("battery.voltage"), 20.0)),
            None,
        );
        assert!(!depends.works(7), "18 V is below 20 V");
        assert!(depends.was_off());
        world.drive_by_hand(shed, 1.0, Instant::now());
        assert!(depends.works(7), "28 V");
        assert_eq!(depends.counted(10), 3, "counted from its return");
        world.drive_by_hand(shed, 0.0, Instant::now());
        assert!(!depends.works(10));
        depends.restart();
        assert_eq!(depends.counted(4), 4);
    }

    /// Outside its range a device is off, at either end, and a range open
    /// at one end is open there.
    #[test]
    fn it_works_only_in_its_range() {
        tcsprotocol::node::physical::provisional::allow_on_this_thread();
        let (world, place) = world_of(MODEL);
        let at = place("box.temperature");
        let works = |least: f64, most: f64| {
            Dependence::new(world.clone(), None, Some((at, least, most)))
                .works(0)
        };
        assert!(works(250.0, 350.0));
        assert!(!works(310.0, 350.0), "too cold");
        assert!(!works(250.0, 290.0), "too hot");
        assert!(works(f64::NEG_INFINITY, 301.0));
        assert!(!works(301.0, f64::INFINITY));
    }
}
