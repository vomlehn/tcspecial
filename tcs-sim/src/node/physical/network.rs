//! A thermal network: the thermal masses joined by links and surfaces,
//! advanced together as one linear system. Experimental and provisional:
//! see `tcsprotocol::node::physical::provisional`.
//!
//! # The arithmetic
//!
//! Each mass `i` has a capacity `C_i` and a temperature `T_i`, and
//!
//! ```text
//! C dT/dt = -K T + q(t)
//! ```
//!
//! where `K` is symmetric: a link's conductance between its two masses, a
//! surface's radiation linearised at its reference, `4 ε σ A T_ref³`, and
//! a mass's own time constant, `C / τ`, to its surroundings. `q` is what
//! drives it: the heat each mass holds from its heaters, the constant part
//! of each surface's linearised loss, the surroundings of a mass with a
//! time constant, and what the Sun and the body it orbits put on each
//! surface.
//!
//! Scaled as `y = Vᵀ C^½ T`, where `V` holds the eigenvectors of
//! `C^-½ K C^-½`, the system falls apart into one equation for each mode,
//! `dy_k/dt = -λ_k y_k + f_k(t)`, each with a closed form for a drive that
//! is a constant and sinusoids: which is every drive here over an interval,
//! the light on a face changing only at events. The eigenvectors are found
//! once, as the world is made, and an advance is a few sums over fixed
//! storage, so nothing is allocated once it runs, and the answer is exact
//! however often the world is asked: advanced a mass at a time, with each
//! link's heat held from the start of an interval, it would not be.
//!
//! # How it is part of the world
//!
//! Each mass in it is a [`NetworkMass`], which holds its inputs into the
//! network and reads its temperature out of it. The first of them in name
//! order advances the whole network and carries its events; the rest only
//! hold and read. Links and surfaces are [`Passive`]: what they do is the
//! network's.

use std::f64::consts::{PI, TAU};

use rand::rngs::StdRng;
use rand::SeedableRng;
use tcsos::sync::{Arc, Mutex, MutexGuard};
use tcsprotocol::node::physical::bodies::{SOLAR_CONSTANT, STEFAN_BOLTZMANN};
use tcsprotocol::node::physical::setting::Wander;
use tcsprotocol::node::physical::surface::{Attitude, Axis, Facing};
use tcsprotocol::node::physical::{thermal_mass, Model, Resolution};

use super::component::Component;
use super::random::{seed_for, settled, wandered};
use super::sun::{Sun, LIGHT, OVERHEAD};
use super::thermal_mass::{heat_of, HEAT, TEMPERATURE};

/// How far from its reference a surface's mass may run before the log says
/// the linearised loss is no longer to be believed, in kelvin.
pub const BELIEVED: f64 = 30.0;

/// A decay rate below which a mode is taken to lose nothing: a network with
/// no surface and no time constant only stores heat.
const STILL: f64 = 1e-12;

/// One mass of the network, as it is driven.
#[derive(Debug)]
struct Mass {
    /// Its name, for the log.
    name: String,
    /// Joules a kelvin.
    capacity: f64,
    /// What it holds from its heaters and whatever else is joined to its
    /// heat, in watts, as of `held_at`.
    heat: f64,
    /// How fast that is changing, in watts a second: a load's heat follows
    /// its battery's voltage.
    rate: f64,
    /// When `heat` was held, in simulated seconds.
    held_at: f64,
    /// What it loses to its own surroundings for each kelvin above them,
    /// `C / τ`, in watts a kelvin; nought for a mass with no time
    /// constant.
    surroundings: f64,
    /// Its surroundings' middle, in kelvin.
    environment: f64,
    /// How far they swing either side, as a sine wave, in kelvin.
    swing: f64,
    /// Its angular frequency, in radians a second.
    omega: f64,
    /// How they wander.
    wander: Wander,
    /// Where they have wandered to, from their middle, in kelvin.
    wandered: f64,
    /// Its own draws, seeded as a lone mass's are.
    rng: StdRng,
}

/// One surface, as it is driven.
#[derive(Debug)]
struct Face {
    /// Its name, for the log.
    name: String,
    /// The mass it is on, by place in the network.
    mass: usize,
    /// Which way it faces.
    facing: Facing,
    /// The sun lighting it, by place in [`Solver::suns`], where one does.
    sun: Option<usize>,
    /// What it absorbs of a watt a square metre of sunlight on it: its
    /// absorptivity times its area.
    absorbs: f64,
    /// What it absorbs of the body's heat, which it takes as a face facing
    /// the body: its emissivity times its area and its view factor.
    infrared: f64,
    /// What it absorbs of the body's reflected sunlight: its
    /// absorptivity times its area and its view factor.
    albedo: f64,
    /// The constant part of its linearised loss, `3 ε σ A T_ref⁴`, in
    /// watts: what is added back to a loss of `4 ε σ A T_ref³ T`.
    returned: f64,
    /// The temperature its loss is linearised at, in kelvin.
    reference: f64,
    /// Whether the log has said it runs far from its reference.
    warned: bool,
    /// For a structure's face, the cosine of the angle between it and the
    /// Sun; `None` for one the Sun never lights.
    direct: Option<Cut>,
    /// For a structure's face, the cosine of the angle between it and the
    /// body below; `None` for one with no body below.
    below: Option<Cut>,
}

/// A sun the network's surfaces are lit by: its own copy, foreseeing the
/// same events as the world's, so that its light is the light the world's
/// sun gives at every moment.
#[derive(Debug)]
struct Lit {
    /// The copy.
    sun: Sun,
    /// The sunlight the body it orbits reflects onto a face square to it,
    /// in watts a square metre, where it orbits one: the Sun's flux, the
    /// body's albedo and the cosine of the beta angle, times the cosine of
    /// the angle from the point beneath the Sun, and nought over the
    /// night side.
    albedo: Option<Cut>,
    /// The body's heat at the vehicle's distance, in watts a square metre;
    /// nought for a sun with no body.
    infrared: f64,
}

/// A constant and a sinusoid of time, `c0 + c cos ωt + s sin ωt`: the
/// cosine of the angle between a face and a source turning at a steady
/// rate, which is what every light on a face is between events.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
struct Wave {
    /// Its constant part.
    c0: f64,
    /// Its cosine part.
    c: f64,
    /// Its sine part.
    s: f64,
    /// Radians a second; nought for a wave that is only its constant.
    omega: f64,
}

impl Wave {
    /// A constant.
    ///
    /// # Arguments
    ///
    /// * `c0` - It.
    ///
    /// # Returns
    ///
    /// The wave that is always it.
    fn steady(c0: f64) -> Wave {
        Wave {
            c0,
            ..Wave::default()
        }
    }

    /// A wave given as a constant and a sinusoid of an angle that turns
    /// at a steady rate, `c0 + c cos θ + s sin θ` with `θ = θ0 + ωt`.
    ///
    /// # Arguments
    ///
    /// * `theta0` - The angle at simulated time nought, in radians.
    /// * `omega`  - How fast it turns, in radians a second.
    /// * `c0`     - The constant part.
    /// * `c`      - The part going as the angle's cosine.
    /// * `s`      - The part going as its sine.
    ///
    /// # Returns
    ///
    /// The same wave, as a sinusoid of time.
    fn turning(theta0: f64, omega: f64, c0: f64, c: f64, s: f64) -> Wave {
        let (sin, cos) = theta0.sin_cos();
        Wave {
            c0,
            c: c * cos + s * sin,
            s: s * cos - c * sin,
            omega,
        }
    }

    /// Its value at a moment.
    ///
    /// # Arguments
    ///
    /// * `t` - Simulated seconds.
    ///
    /// # Returns
    ///
    /// It.
    fn at(&self, t: f64) -> f64 {
        let (sin, cos) = (self.omega * t).sin_cos();
        self.c0 + self.c * cos + self.s * sin
    }

    /// The next moment after one at which it crosses nought.
    ///
    /// # Arguments
    ///
    /// * `t` - Simulated seconds.
    ///
    /// # Returns
    ///
    /// Simulated seconds, after `t`, or infinity for a wave that never
    /// crosses.
    fn next_zero(&self, t: f64) -> f64 {
        let r = self.c.hypot(self.s);
        if self.omega == 0.0 || r <= self.c0.abs() {
            return f64::INFINITY;
        }
        // c cos ωt + s sin ωt is r cos(ωt - φ), nought where its cosine
        // is -c0 / r.
        let phi = self.s.atan2(self.c);
        let a = (-self.c0 / r).acos();
        let now = self.omega * t;
        let mut next = f64::INFINITY;
        for root in [phi + a, phi - a] {
            let ahead = (root - now).rem_euclid(TAU);
            // A crossing just passed, found again a rounding error after
            // itself, is not another.
            let ahead = if ahead < 1e-9 { ahead + TAU } else { ahead };
            next = next.min(t + ahead / self.omega);
        }
        next
    }
}

/// A wave cut off where it goes below nought -- a source behind a face --
/// with the cuts foreseen as events.
#[derive(Debug, Clone, Copy)]
struct Cut {
    /// The wave.
    wave: Wave,
    /// Whether it is above nought, held to the next cut.
    on: bool,
    /// When it next crosses.
    next: f64,
}

impl Cut {
    /// Makes one, as of simulated time nought.
    ///
    /// # Arguments
    ///
    /// * `wave` - The wave it cuts.
    ///
    /// # Returns
    ///
    /// It.
    fn new(wave: Wave) -> Cut {
        let mut cut = Cut {
            wave,
            on: false,
            next: 0.0,
        };
        cut.from(0.0);
        cut
    }

    /// Sets where it is from a moment to its next cut.
    ///
    /// # Arguments
    ///
    /// * `at` - Simulated seconds: now.
    fn from(&mut self, at: f64) {
        self.next = self.wave.next_zero(at);
        let middle = if self.next.is_finite() {
            (at + self.next) / 2.0
        } else {
            at
        };
        self.on = self.wave.at(middle) > 0.0;
    }

    /// Lets its cut happen, if one is due.
    ///
    /// # Arguments
    ///
    /// * `at` - Now, in simulated seconds.
    fn event(&mut self, at: f64) {
        if self.next <= at + 1e-9 {
            self.from(at);
        }
    }
}

/// The network, which its masses share.
#[derive(Debug)]
pub struct Solver {
    /// Its masses, in name order.
    masses: Vec<Mass>,
    /// The surfaces on them.
    faces: Vec<Face>,
    /// The suns lighting them.
    suns: Vec<Lit>,
    /// The eigenvalues, one a mode, in a second.
    lambda: Vec<f64>,
    /// The eigenvectors, `v[i * n + k]` the `i`th part of the `k`th.
    v: Vec<f64>,
    /// `C^-½` and `C^½`, a mass at a time.
    root: Vec<f64>,
    /// Where each mode is.
    y: Vec<f64>,
    /// Each mass's temperature, as of the last advance.
    temperature: Vec<f64>,
    /// Where it has been advanced to, in simulated seconds.
    now: f64,
    /// Room for the drive's constant part, mass by mass, in watts.
    q: Vec<f64>,
    /// And its cosine parts, `qc[j * n + i]` for frequency `j`.
    qc: Vec<f64>,
    /// And its sine parts.
    qs: Vec<f64>,
    /// The drive's ramp, mass by mass, in watts a second.
    qr: Vec<f64>,
    /// The drive's constant part, mode by mode.
    f: Vec<f64>,
    /// Its ramp, mode by mode, from the start of the interval.
    g: Vec<f64>,
    /// Its cosine parts, mode by mode.
    fc: Vec<f64>,
    /// Its sine parts, mode by mode.
    fs: Vec<f64>,
    /// The frequencies there are: each swinging mass's and each orbit's,
    /// in radians a second.
    omegas: Vec<f64>,
}

impl Solver {
    /// Makes the network of the masses links and surfaces name.
    ///
    /// # Arguments
    ///
    /// * `model` - The physical model, resolved and checked.
    /// * `seed`  - The run's seed, from which each mass's draws are seeded
    ///             as a lone mass's are.
    ///
    /// # Returns
    ///
    /// The network and the names of its masses in its order, which is
    /// name order; `None` for a model with no links and no surfaces.
    pub fn new(model: &Model, seed: u64) -> Option<(Solver, Vec<String>)> {
        let mut named: Vec<&str> = model
            .components
            .iter()
            .flat_map(|c| match &c.what {
                Resolution::ThermalLink(link) => {
                    link.between.iter().map(String::as_str).collect()
                }
                Resolution::Surface(surface) => vec![surface.at.as_str()],
                _ => Vec::new(),
            })
            .collect();
        // A mass a load or a solar array heats is one too: what they give
        // follows a battery's voltage, a ramp a lone mass cannot follow.
        named.extend(ramped(model).map(|(_, mass)| mass));
        named.sort_unstable();
        named.dedup();
        if named.is_empty() {
            return None;
        }
        let place = |name: &str| named.binary_search(&name).ok();
        let figures_of = |name: &str| {
            model.components.iter().find_map(|c| match &c.what {
                Resolution::ThermalMass(m) if c.name == name => Some(*m),
                _ => None,
            })
        };
        let n = named.len();
        let mut masses = Vec::with_capacity(n);
        let mut start = Vec::with_capacity(n);
        let mut omegas: Vec<f64> = Vec::new();
        for name in &named {
            let m: thermal_mass::Resolved =
                figures_of(name).expect("the model's check: a thermal mass");
            let mut rng = StdRng::seed_from_u64(seed_for(
                seed,
                &format!("component:{name}"),
            ));
            let wander = settled(&m.wander, &mut rng);
            let tau = m.time_constant.map(|t| t.as_secs_f64());
            let omega = if m.swing > 0.0 {
                TAU / m.period.as_secs_f64()
            } else {
                0.0
            };
            if omega > 0.0 && !omegas.contains(&omega) {
                omegas.push(omega);
            }
            start.push(m.start.unwrap_or(m.environment + wander));
            masses.push(Mass {
                name: name.to_string(),
                capacity: m.capacity,
                heat: 0.0,
                rate: 0.0,
                held_at: 0.0,
                surroundings: tau.map_or(0.0, |tau| m.capacity / tau),
                environment: m.environment,
                swing: m.swing,
                omega,
                wander: m.wander,
                wandered: wander,
                rng,
            });
        }

        // The conductances.
        let mut k = vec![0.0; n * n];
        for (i, mass) in masses.iter().enumerate() {
            k[i * n + i] += mass.surroundings;
        }
        let mut suns: Vec<(String, Lit)> = Vec::new();
        let mut faces = Vec::new();
        for component in &model.components {
            match &component.what {
                Resolution::ThermalLink(link) => {
                    let a = place(&link.between[0]).expect("in the network");
                    let b = place(&link.between[1]).expect("in the network");
                    let g = link.conductance;
                    k[a * n + a] += g;
                    k[b * n + b] += g;
                    k[a * n + b] -= g;
                    k[b * n + a] -= g;
                }
                Resolution::Surface(surface) => {
                    let i = place(&surface.at).expect("in the network");
                    let tr = surface.reference;
                    let radiates =
                        surface.emissivity * STEFAN_BOLTZMANN * surface.area;
                    k[i * n + i] += 4.0 * radiates * tr.powi(3);
                    let sun = surface.sun.as_deref().map(|name| {
                        lit_by(model, name, &mut suns, &mut omegas)
                    });
                    let figures = sun.map(|s| sun_figures(model, &suns[s].0));
                    // What fraction of the face's sky the body fills: as
                    // stated, or the whole disc below a face looking
                    // straight down. A structure's face takes that times
                    // the cosine of its tilt from straight down, which is
                    // exact while it sees the whole disc and gives nothing
                    // to a face edge on, which in truth sees a sliver.
                    let disc = || {
                        let orbit = figures
                            .and_then(|f| f.orbit)
                            .expect("the model's check: an orbit");
                        let r = orbit.radius / (orbit.radius + orbit.altitude);
                        r * r
                    };
                    let (view, direct, below) = match (surface.facing, figures)
                    {
                        (Facing::Nadir, _) => (
                            surface.view_factor.unwrap_or_else(disc),
                            None,
                            None,
                        ),
                        (Facing::Face(attitude, axis), Some(f)) => {
                            let (direct, below) =
                                face_waves(attitude, axis, &f);
                            for wave in [Some(direct), below].iter().flatten() {
                                if wave.omega > 0.0
                                    && !omegas.contains(&wave.omega)
                                {
                                    omegas.push(wave.omega);
                                }
                            }
                            (
                                if below.is_some() { disc() } else { 0.0 },
                                Some(Cut::new(direct)),
                                below.map(Cut::new),
                            )
                        }
                        _ => (0.0, None, None),
                    };
                    // Solar cells carry part of what they absorb away as
                    // power: what their array gives out, where an array is
                    // on the face's mass, and otherwise their efficiency's
                    // share, as though it were always drawn.
                    let arrayed = ramped(model).any(|(from, mass)| {
                        matches!(from, Resolution::SolarArray(_))
                            && mass == surface.at
                    });
                    let efficiency =
                        if arrayed { 0.0 } else { surface.efficiency };
                    let absorbs = surface.absorptivity
                        * (1.0 - efficiency)
                        * surface.area;
                    faces.push(Face {
                        name: component.name.clone(),
                        mass: i,
                        facing: surface.facing,
                        sun,
                        absorbs,
                        infrared: surface.emissivity * surface.area * view,
                        albedo: surface.absorptivity * surface.area * view,
                        returned: 3.0 * radiates * tr.powi(4),
                        reference: tr,
                        warned: false,
                        direct,
                        below,
                    });
                }
                _ => {}
            }
        }

        // The modes, of C^-½ K C^-½.
        let root: Vec<f64> =
            masses.iter().map(|m| 1.0 / m.capacity.sqrt()).collect();
        let mut a = k.clone();
        for i in 0..n {
            for j in 0..n {
                a[i * n + j] *= root[i] * root[j];
            }
        }
        let (lambda, v) = eigen(a, n);
        let mut solver = Solver {
            masses,
            faces,
            suns: suns.into_iter().map(|(_, lit)| lit).collect(),
            lambda,
            v,
            y: vec![0.0; n],
            temperature: start,
            now: 0.0,
            q: vec![0.0; n],
            qc: vec![0.0; n * omegas.len()],
            qs: vec![0.0; n * omegas.len()],
            qr: vec![0.0; n],
            f: vec![0.0; n],
            g: vec![0.0; n],
            fc: vec![0.0; n * omegas.len()],
            fs: vec![0.0; n * omegas.len()],
            omegas,
            root,
        };
        for kk in 0..n {
            solver.y[kk] = (0..n)
                .map(|i| {
                    solver.v[i * n + kk] * solver.temperature[i]
                        / solver.root[i]
                })
                .sum();
        }
        let names = named.iter().map(|s| s.to_string()).collect();
        Some((solver, names))
    }

    /// Works out what drives it over an interval: the constant part, the
    /// ramp and the sinusoids, mass by mass and then mode by mode, into its
    /// fixed room.
    ///
    /// # Arguments
    ///
    /// * `from` - Where the interval begins, in simulated seconds.
    fn drive(&mut self, from: f64) {
        let n = self.masses.len();
        let w = self.omegas.len();
        self.qc.fill(0.0);
        self.qs.fill(0.0);
        for (i, mass) in self.masses.iter().enumerate() {
            self.q[i] = mass.heat
                // From when it was held: the world holds again at the start
                // of every interval whose inputs moved, so this is nought
                // today, but a ramp is right without counting on it.
                + mass.rate * (from - mass.held_at)
                + mass.surroundings * (mass.environment + mass.wandered);
            self.qr[i] = mass.rate;
            if mass.swing > 0.0 && mass.surroundings > 0.0 {
                let j = slot(&self.omegas, mass.omega);
                self.qs[j * n + i] += mass.surroundings * mass.swing;
            }
        }
        let omegas = &self.omegas;
        for face in &self.faces {
            let i = face.mass;
            self.q[i] += face.returned;
            let Some(s) = face.sun else { continue };
            let lit = &self.suns[s];
            let flux = |terminal| SOLAR_CONSTANT * lit.sun.output(terminal);
            let (q, qc, qs) = (&mut self.q, &mut self.qc, &mut self.qs);
            let mut add = |scale: f64, a: &Wave, b: Option<&Wave>| {
                add_wave((q, qc, qs), omegas, n, i, scale, a, b)
            };
            let albedo = lit.albedo.as_ref().filter(|a| a.on);
            match face.facing {
                Facing::Sun => {
                    add(face.absorbs * flux(LIGHT), &Wave::steady(1.0), None)
                }
                Facing::Level => {
                    add(face.absorbs * flux(OVERHEAD), &Wave::steady(1.0), None)
                }
                Facing::Nadir => {
                    add(face.infrared * lit.infrared, &Wave::steady(1.0), None);
                    if let Some(albedo) = albedo {
                        add(face.albedo, &albedo.wave, None);
                    }
                }
                Facing::Face(..) => {
                    if let Some(direct) = face.direct.filter(|d| d.on) {
                        add(face.absorbs * flux(LIGHT), &direct.wave, None);
                    }
                    if let Some(below) = face.below.filter(|b| b.on) {
                        add(face.infrared * lit.infrared, &below.wave, None);
                        if let Some(albedo) = albedo {
                            add(face.albedo, &below.wave, Some(&albedo.wave));
                        }
                    }
                }
                Facing::Space => {}
            }
        }
        for k in 0..n {
            let (mut f, mut g) = (0.0, 0.0);
            for i in 0..n {
                f += self.v[i * n + k] * self.root[i] * self.q[i];
                g += self.v[i * n + k] * self.root[i] * self.qr[i];
            }
            self.f[k] = f;
            self.g[k] = g;
            for j in 0..w {
                let (mut c, mut s) = (0.0, 0.0);
                for i in 0..n {
                    let scale = self.v[i * n + k] * self.root[i];
                    c += scale * self.qc[j * n + i];
                    s += scale * self.qs[j * n + i];
                }
                self.fc[j * n + k] = c;
                self.fs[j * n + k] = s;
            }
        }
    }

    /// Advances every mass across an interval, exactly.
    ///
    /// # Arguments
    ///
    /// * `from` - Where it is, in simulated seconds.
    /// * `to`   - Where to bring it.
    fn advance(&mut self, from: f64, to: f64) {
        let dt = to - from;
        if dt <= 0.0 || to <= self.now {
            return;
        }
        self.drive(from);
        let n = self.masses.len();
        for k in 0..n {
            let lambda = self.lambda[k];
            let (f0, g, mut y) = (self.f[k], self.g[k], self.y[k]);
            if lambda < STILL {
                // Stores heat and loses none: the drive's integral.
                y += f0 * dt + g * dt * dt / 2.0;
                for (j, omega) in self.omegas.iter().enumerate() {
                    let (a, b) = (self.fc[j * n + k], self.fs[j * n + k]);
                    y += a / omega
                        * ((omega * to).sin() - (omega * from).sin())
                        - b / omega
                            * ((omega * to).cos() - (omega * from).cos());
                }
            } else {
                // The drive's own answer, and what is left of the
                // difference from it decaying.
                let particular = |t: f64| {
                    let mut p = f0 / lambda
                        + g * ((t - from) / lambda - 1.0 / lambda.powi(2));
                    for (j, omega) in self.omegas.iter().enumerate() {
                        let (a, b) = (self.fc[j * n + k], self.fs[j * n + k]);
                        let d = lambda * lambda + omega * omega;
                        let c = (lambda * a - omega * b) / d;
                        let s = (lambda * b + omega * a) / d;
                        p += c * (omega * t).cos() + s * (omega * t).sin();
                    }
                    p
                };
                y = particular(to)
                    + (y - particular(from)) * (-lambda * dt).exp();
            }
            self.y[k] = y;
        }
        for i in 0..n {
            let mut t = 0.0;
            for k in 0..n {
                t += self.v[i * n + k] * self.y[k];
            }
            self.temperature[i] = t * self.root[i];
        }
        for mass in &mut self.masses {
            mass.wandered =
                wandered(mass.wandered, &mass.wander, dt, &mut mass.rng);
        }
        for face in &mut self.faces {
            let t = self.temperature[face.mass];
            if !face.warned && (t - face.reference).abs() > BELIEVED {
                face.warned = true;
                // Said once a surface, on stderr as the world's other
                // faults are: a model showing a temperature its sums no
                // longer hold to is not to be believed unremarked.
                eprintln!(
                    "surface \"{}\": {} is at {t:.1} K, more than \
                     {BELIEVED} K from the surface's reference of {} K, and \
                     its loss to space is understated there, so it runs \
                     warm: state a reference nearer where it runs",
                    face.name, self.masses[face.mass].name, face.reference
                );
            }
        }
        self.now = to;
    }

    /// Says when the light on any of its surfaces next changes.
    ///
    /// # Arguments
    ///
    /// * `now` - Where it is, in simulated seconds.
    ///
    /// # Returns
    ///
    /// When, in simulated seconds, or `None` where nothing lit changes.
    fn next_event(&self, now: f64) -> Option<f64> {
        self.suns
            .iter()
            .flat_map(|lit| {
                [lit.sun.next_event(now), lit.albedo.as_ref().map(|a| a.next)]
            })
            .chain(self.faces.iter().flat_map(|face| {
                [face.direct.map(|d| d.next), face.below.map(|b| b.next)]
            }))
            .flatten()
            .filter(|t| t.is_finite())
            .min_by(f64::total_cmp)
    }

    /// Lets every change of light due now happen.
    ///
    /// # Arguments
    ///
    /// * `at` - Now, in simulated seconds.
    fn event(&mut self, at: f64) {
        for lit in &mut self.suns {
            if lit.sun.next_event(at).is_some_and(|due| due <= at + 1e-9) {
                lit.sun.event(at);
            }
            if let Some(albedo) = &mut lit.albedo {
                albedo.event(at);
            }
        }
        for face in &mut self.faces {
            for cut in [&mut face.direct, &mut face.below].into_iter().flatten()
            {
                cut.event(at);
            }
        }
    }
}

/// The masses whose heat a load or a solar array is joined to, by `at` or
/// by hand.
///
/// # Arguments
///
/// * `model` - The model.
///
/// # Returns
///
/// What heats each, and the mass's name.
fn ramped(model: &Model) -> impl Iterator<Item = (&Resolution, &str)> {
    model.connections.iter().filter_map(|joined| {
        let from = &model.components[joined.from.component];
        let to = &model.components[joined.to.component];
        let heats = matches!(
            from.what,
            Resolution::Load(_) | Resolution::SolarArray(_)
        ) && from.what.terminals()[joined.from.terminal].name
            == "heat";
        let mass = matches!(to.what, Resolution::ThermalMass(_));
        (heats && mass).then_some((&from.what, to.name.as_str()))
    })
}

/// Finds the place of a frequency among the network's.
///
/// # Arguments
///
/// * `omegas` - The network's frequencies.
/// * `omega`  - One of them.
///
/// # Returns
///
/// Its place.
fn slot(omegas: &[f64], omega: f64) -> usize {
    omegas
        .iter()
        .position(|w| *w == omega)
        .expect("every frequency listed as the network was made")
}

/// Finds a sun's figures by its name.
///
/// # Arguments
///
/// * `model` - The model, checked to have it.
/// * `name`  - The sun's name.
///
/// # Returns
///
/// Its figures.
fn sun_figures(
    model: &Model,
    name: &str,
) -> tcsprotocol::node::physical::sun::Resolved {
    model
        .components
        .iter()
        .find_map(|c| match &c.what {
            Resolution::Sun(sun) if c.name == name => Some(*sun),
            _ => None,
        })
        .expect("the model's check: a sun")
}

/// The place of a sun among the network's, making its copy the first time
/// a surface names it.
///
/// # Arguments
///
/// * `model`  - The model.
/// * `name`   - The sun's name.
/// * `suns`   - The network's suns so far, by name.
/// * `omegas` - The network's frequencies, to which an orbit's is added.
///
/// # Returns
///
/// Its place.
fn lit_by(
    model: &Model,
    name: &str,
    suns: &mut Vec<(String, Lit)>,
    omegas: &mut Vec<f64>,
) -> usize {
    if let Some(at) = suns.iter().position(|(n, _)| n == name) {
        return at;
    }
    let figures = sun_figures(model, name);
    let albedo = figures.orbit.zip(figures.body).map(|(orbit, body)| {
        let omega = TAU / figures.period.as_secs_f64();
        // A face's albedo is the product of two waves at the orbit's rate,
        // which has a part at twice it.
        for omega in [omega, 2.0 * omega] {
            if !omegas.contains(&omega) {
                omegas.push(omega);
            }
        }
        let peak =
            SOLAR_CONSTANT * figures.light * body.albedo * orbit.beta.cos();
        Cut::new(Wave::turning(orbit_angle(&figures), omega, 0.0, peak, 0.0))
    });
    suns.push((
        name.to_string(),
        Lit {
            sun: Sun::new(figures),
            albedo,
            infrared: figures
                .body
                .map_or(0.0, |body| body.infrared(figures.distance)),
        },
    ));
    suns.len() - 1
}

/// Where round its orbit a sun's vehicle is at simulated time nought,
/// from the point beneath the Sun.
///
/// # Arguments
///
/// * `figures` - The sun's figures.
///
/// # Returns
///
/// Radians.
fn orbit_angle(figures: &tcsprotocol::node::physical::sun::Resolved) -> f64 {
    // Its sunlight begins at the start of its sunlit arc, which is centred
    // on the point beneath the Sun.
    -PI * (1.0 - figures.eclipse) + TAU * figures.start
}

/// How a structure's face is lit, by its attitude: the cosine of the angle
/// between it and the Sun, and between it and the body below, each as a
/// wave. See `docs/tcs-sim-design.rst`, "Attitude", for the axes.
///
/// # Arguments
///
/// * `attitude` - Which way the structure points.
/// * `axis`     - Which way the face faces, in the structure's axes.
/// * `figures`  - The sun's figures, checked to suit the attitude.
///
/// # Returns
///
/// The Sun's wave, and the body's, where there is a body below.
fn face_waves(
    attitude: Attitude,
    axis: Axis,
    figures: &tcsprotocol::node::physical::sun::Resolved,
) -> (Wave, Option<Wave>) {
    let [x, y, z] = axis.vector();
    // In orbit: e1 towards the Sun's direction in the orbit's plane, e2
    // along the path at the point beneath the Sun, n square to the plane;
    // the Sun is cos β e1 + sin β n, the vehicle at cos θ e1 + sin θ e2.
    let orbit = figures.orbit.map(|orbit| {
        let omega = TAU / figures.period.as_secs_f64();
        (orbit_angle(figures), omega, orbit.beta.sin_cos())
    });
    match (attitude, orbit) {
        // +Z towards the Sun, +X along e2.
        (Attitude::SunPointing, None) => (Wave::steady(z), None),
        (Attitude::SunPointing, Some((theta0, omega, (sb, cb)))) => (
            Wave::steady(z),
            Some(Wave::turning(theta0, omega, 0.0, y * sb - z * cb, -x)),
        ),
        // -Z at the body, +X along the path, +Y square to the plane.
        (Attitude::NadirPointing, Some((theta0, omega, (sb, cb)))) => (
            Wave::turning(theta0, omega, y * sb, z * cb, -x * cb),
            Some(Wave::steady(-z)),
        ),
        // +X along e1, +Y along e2, +Z square to the plane.
        (Attitude::Inertial, Some((theta0, omega, (sb, cb)))) => (
            Wave::steady(x * cb + z * sb),
            Some(Wave::turning(theta0, omega, 0.0, -x, -y)),
        ),
        // +Z square to the Sun, +X towards it at the start.
        (Attitude::Cruise(spin), _) => {
            (Wave::turning(0.0, TAU / spin, 0.0, x, y), None)
        }
        // +Z up, +X north, +Y west: the Sun's direction is sinusoids of
        // its hour angle, nought at noon.
        (Attitude::Landed, _) => {
            let surface = figures.surface.expect("the check: a latitude");
            let (sp, cp) = surface.latitude.sin_cos();
            let (sd, cd) = surface.declination.sin_cos();
            let theta0 = TAU * (figures.start - 0.5);
            (
                Wave::turning(
                    theta0,
                    TAU / surface.day,
                    x * cp * sd + z * sp * sd,
                    -x * sp * cd + z * cp * cd,
                    y * cd,
                ),
                None,
            )
        }
        (Attitude::NadirPointing | Attitude::Inertial, None) => {
            unreachable!("the check: these attitudes are in orbit")
        }
    }
}

/// Adds the drive of one light on one mass: a scale times a wave, or times
/// the product of two waves turning at the same rate, which has parts at
/// that rate and twice it.
///
/// # Arguments
///
/// * `room`   - The drive's constant, cosine and sine parts.
/// * `omegas` - The network's frequencies.
/// * `n`      - How many masses.
/// * `i`      - The mass.
/// * `scale`  - What a unit of the wave gives, in watts.
/// * `a`      - The wave.
/// * `b`      - The other wave, or `None` for one that is always one.
fn add_wave(
    room: (&mut [f64], &mut [f64], &mut [f64]),
    omegas: &[f64],
    n: usize,
    i: usize,
    scale: f64,
    a: &Wave,
    b: Option<&Wave>,
) {
    let (q, qc, qs) = room;
    let b = b.copied().unwrap_or(Wave::steady(1.0));
    let omega = if a.omega > 0.0 { a.omega } else { b.omega };
    let parts = [
        (0.0, a.c0 * b.c0 + (a.c * b.c + a.s * b.s) / 2.0, 0.0),
        (omega, a.c0 * b.c + b.c0 * a.c, a.c0 * b.s + b.c0 * a.s),
        (
            2.0 * omega,
            (a.c * b.c - a.s * b.s) / 2.0,
            (a.c * b.s + a.s * b.c) / 2.0,
        ),
    ];
    for (w, c, s) in parts {
        if w == 0.0 {
            q[i] += scale * c;
            continue;
        }
        if c != 0.0 || s != 0.0 {
            let j = slot(omegas, w);
            qc[j * n + i] += scale * c;
            qs[j * n + i] += scale * s;
        }
    }
}

/// The eigenvalues and eigenvectors of a symmetric matrix, by Jacobi's
/// rotations: few masses, once, as the world is made.
///
/// # Arguments
///
/// * `a` - The matrix, `a[i * n + j]`, which it uses up.
/// * `n` - Its size.
///
/// # Returns
///
/// The eigenvalues, and the eigenvectors as columns, `v[i * n + k]`.
fn eigen(mut a: Vec<f64>, n: usize) -> (Vec<f64>, Vec<f64>) {
    let mut v = vec![0.0; n * n];
    for i in 0..n {
        v[i * n + i] = 1.0;
    }
    for _ in 0..100 {
        let off: f64 = (0..n)
            .flat_map(|i| (0..n).filter(move |j| *j != i).map(move |j| (i, j)))
            .map(|(i, j)| a[i * n + j] * a[i * n + j])
            .sum();
        let size: f64 = a.iter().map(|x| x * x).sum();
        if off <= 1e-30 * size.max(1e-300) {
            break;
        }
        for p in 0..n {
            for q in p + 1..n {
                let apq = a[p * n + q];
                if apq == 0.0 {
                    continue;
                }
                let theta = (a[q * n + q] - a[p * n + p]) / (2.0 * apq);
                let t = theta.signum()
                    / (theta.abs() + (theta * theta + 1.0).sqrt());
                let t = if theta == 0.0 { 1.0 } else { t };
                let c = 1.0 / (t * t + 1.0).sqrt();
                let s = t * c;
                for kk in 0..n {
                    let (akp, akq) = (a[kk * n + p], a[kk * n + q]);
                    a[kk * n + p] = c * akp - s * akq;
                    a[kk * n + q] = s * akp + c * akq;
                }
                for kk in 0..n {
                    let (apk, aqk) = (a[p * n + kk], a[q * n + kk]);
                    a[p * n + kk] = c * apk - s * aqk;
                    a[q * n + kk] = s * apk + c * aqk;
                }
                for kk in 0..n {
                    let (vkp, vkq) = (v[kk * n + p], v[kk * n + q]);
                    v[kk * n + p] = c * vkp - s * vkq;
                    v[kk * n + q] = s * vkp + c * vkq;
                }
            }
        }
    }
    ((0..n).map(|i| a[i * n + i].max(0.0)).collect(), v)
}

/// A network shared by its masses.
pub type Shared = Arc<Mutex<Solver>>;

/// Takes a network's lock, a poisoned one as it stands, as the world does
/// its own.
///
/// # Arguments
///
/// * `shared` - The network.
///
/// # Returns
///
/// It, locked.
fn locked(shared: &Shared) -> MutexGuard<'_, Solver> {
    shared.lock().unwrap_or_else(|e| e.into_inner())
}

/// One thermal mass in a network.
#[derive(Debug)]
pub struct NetworkMass {
    /// The network.
    shared: Shared,
    /// Its place in the network.
    place: usize,
    /// Its figures, for what its own heaters give.
    figures: thermal_mass::Resolved,
}

impl NetworkMass {
    /// Makes one mass of a network.
    ///
    /// # Arguments
    ///
    /// * `shared`  - The network.
    /// * `place`   - Its place in it.
    /// * `figures` - What the model says of it.
    ///
    /// # Returns
    ///
    /// The mass.
    pub fn new(
        shared: Shared,
        place: usize,
        figures: thermal_mass::Resolved,
    ) -> NetworkMass {
        NetworkMass {
            shared,
            place,
            figures,
        }
    }
}

impl Component for NetworkMass {
    fn hold(&mut self, inputs: &[f64]) {
        let mut solver = locked(&self.shared);
        let now = solver.now;
        let mass = &mut solver.masses[self.place];
        mass.heat = heat_of(&self.figures, inputs);
        mass.held_at = now;
    }

    fn hold_rates(&mut self, rates: &[f64]) {
        locked(&self.shared).masses[self.place].rate = rates[HEAT];
    }

    fn advance(&mut self, from: f64, to: f64) {
        // The first advances them all; the rest find it done.
        if self.place == 0 {
            locked(&self.shared).advance(from, to);
        }
    }

    fn output(&self, terminal: usize) -> f64 {
        match terminal {
            TEMPERATURE => locked(&self.shared).temperature[self.place],
            _ => 0.0,
        }
    }

    fn next_event(&self, now: f64) -> Option<f64> {
        if self.place == 0 {
            locked(&self.shared).next_event(now)
        } else {
            None
        }
    }

    fn event(&mut self, at: f64) {
        if self.place == 0 {
            locked(&self.shared).event(at);
        }
    }
}

/// A link or a surface: no terminals, and nothing of its own to do, its
/// work being its network's.
#[derive(Debug, Default)]
pub struct Passive;

impl Component for Passive {
    fn hold(&mut self, _inputs: &[f64]) {}

    fn advance(&mut self, _from: f64, _to: f64) {}

    fn output(&self, _terminal: usize) -> f64 {
        0.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tcsprotocol::node::physical::sun::{Orbit, Resolved, Surface};
    use tcsprotocol::node::physical::surface::AXES;

    /// The dot product of two vectors.
    ///
    /// # Arguments
    ///
    /// * `a` - One.
    /// * `b` - The other.
    ///
    /// # Returns
    ///
    /// It.
    fn dot(a: [f64; 3], b: [f64; 3]) -> f64 {
        a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
    }

    /// The cross product of two vectors.
    ///
    /// # Arguments
    ///
    /// * `a` - The first.
    /// * `b` - The second.
    ///
    /// # Returns
    ///
    /// `a × b`.
    fn cross(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
        [
            a[1] * b[2] - a[2] * b[1],
            a[2] * b[0] - a[0] * b[2],
            a[0] * b[1] - a[1] * b[0],
        ]
    }

    /// A face's normal, from the structure's axes and its own.
    ///
    /// # Arguments
    ///
    /// * `axes` - The structure's X, Y and Z, in the outside frame.
    /// * `face` - The face's direction in the structure's.
    ///
    /// # Returns
    ///
    /// The face's normal, in the outside frame.
    fn normal(axes: [[f64; 3]; 3], face: [f64; 3]) -> [f64; 3] {
        let mut n = [0.0; 3];
        for (axis, part) in axes.iter().zip(face) {
            for (n, a) in n.iter_mut().zip(axis) {
                *n += part * a;
            }
        }
        n
    }

    /// Each attitude's waves are the cosines its axes give, worked out here
    /// with vectors, at every face and many moments.
    #[test]
    fn each_attitude_lights_each_face_as_its_axes_say() {
        let (beta, period) = (0.5f64, 5_400.0);
        let orbiting = Resolved {
            period: std::time::Duration::from_secs_f64(period),
            eclipse: 0.3,
            start: 0.1,
            light: 1.0,
            distance: 1.0,
            orbit: Some(Orbit {
                radius: 6.4e6,
                altitude: 4e5,
                beta,
            }),
            ..Default::default()
        };
        let day = 86_400.0;
        let (lat, dec) = (0.7f64, -0.3f64);
        let landed = Resolved {
            start: 0.2,
            light: 1.0,
            distance: 1.0,
            surface: Some(Surface {
                day,
                latitude: lat,
                declination: dec,
            }),
            ..Default::default()
        };
        let between = Resolved {
            light: 1.0,
            distance: 1.0,
            ..Default::default()
        };
        // The outside frame in orbit: e1 towards the Sun's direction in
        // the plane, e2 along the path beneath the Sun, n square to it.
        let sun = [beta.cos(), 0.0, beta.sin()];
        let theta0 = orbit_angle(&orbiting);
        let theta = move |t: f64| theta0 + TAU * t / period;
        let spin = 1_000.0;
        type Frame = Box<dyn Fn(f64) -> ([[f64; 3]; 3], [f64; 3], f64)>;
        // Each attitude: its axes, the Sun's direction and the body's
        // below, where it has one, at a moment.
        let cases: Vec<(Attitude, &Resolved, Frame)> = vec![
            (
                Attitude::NadirPointing,
                &orbiting,
                Box::new(move |t| {
                    let (s, c) = theta(t).sin_cos();
                    let up = [c, s, 0.0];
                    let x = [-s, c, 0.0];
                    ([x, cross(up, x), up], sun, 1.0)
                }),
            ),
            (
                Attitude::Inertial,
                &orbiting,
                Box::new(move |_| {
                    (
                        [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
                        sun,
                        1.0,
                    )
                }),
            ),
            (
                Attitude::SunPointing,
                &orbiting,
                Box::new(move |_| {
                    let x = [0.0, 1.0, 0.0];
                    ([x, cross(sun, x), sun], sun, 1.0)
                }),
            ),
            (
                Attitude::Cruise(spin),
                &between,
                Box::new(move |t| {
                    // The Sun along the outside's X; the structure turning
                    // about Z, its X on the Sun at the start.
                    let (s, c) = (TAU * t / spin).sin_cos();
                    (
                        [[c, -s, 0.0], [s, c, 0.0], [0.0, 0.0, 1.0]],
                        [1.0, 0.0, 0.0],
                        0.0,
                    )
                }),
            ),
            (
                Attitude::Landed,
                &landed,
                Box::new(move |t| {
                    // Equatorial axes at the place: towards its meridian
                    // on the equator, east, and the pole.
                    let h = TAU * (t / day + 0.2 - 0.5);
                    let sun =
                        [dec.cos() * h.cos(), -dec.cos() * h.sin(), dec.sin()];
                    let up = [lat.cos(), 0.0, lat.sin()];
                    let north = [-lat.sin(), 0.0, lat.cos()];
                    let west = [0.0, -1.0, 0.0];
                    ([north, west, up], sun, 0.0)
                }),
            ),
        ];
        for (attitude, figures, frame) in &cases {
            for (name, axis) in AXES {
                let (direct, below) = face_waves(*attitude, axis, figures);
                for k in 0..50 {
                    let t = 997.0 * f64::from(k);
                    let (axes, sun, has_body) = frame(t);
                    let n = normal(axes, axis.vector());
                    let want = dot(n, sun);
                    let got = direct.at(t);
                    assert!(
                        (got - want).abs() < 1e-9,
                        "{attitude:?} {name} at {t}: sun {got}, {want}"
                    );
                    if has_body > 0.0 {
                        let (s, c) = theta(t).sin_cos();
                        let want = -dot(n, [c, s, 0.0]);
                        let got = below.expect("a body below").at(t);
                        assert!(
                            (got - want).abs() < 1e-9,
                            "{attitude:?} {name} at {t}: body {got}, {want}"
                        );
                    } else {
                        assert!(below.is_none(), "{attitude:?} {name}");
                    }
                }
            }
        }
    }

    /// A wave's crossings are where it changes sign, and a cut is on only
    /// between those where it is above nought.
    #[test]
    fn a_cut_is_on_where_its_wave_is_above_nought() {
        let wave = Wave {
            c0: 0.3,
            c: 0.5,
            s: -0.7,
            omega: 0.01,
        };
        let mut cut = Cut::new(wave);
        let mut t = 0.0;
        for _ in 0..20 {
            let next = cut.next;
            assert!(next > t);
            assert!(wave.at(next).abs() < 1e-9, "a crossing at {next}");
            for k in 1..10 {
                let between = t + (next - t) * f64::from(k) / 10.0;
                assert_eq!(wave.at(between) > 0.0, cut.on, "at {between}");
            }
            t = next;
            cut.event(t);
        }
        let never = Cut::new(Wave { c0: -2.0, ..wave });
        assert!(!never.on && never.next.is_infinite());
    }
}
