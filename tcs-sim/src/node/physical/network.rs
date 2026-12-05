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
use tcsprotocol::node::physical::surface::Facing;
use tcsprotocol::node::physical::{thermal_mass, Model, Resolution};

use super::component::Component;
use super::random::{seed_for, settled, wandered};
use super::sun::{Sun, LIGHT, OVERHEAD};
use super::thermal_mass::{heat_of, TEMPERATURE};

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
    /// What it holds from its heaters, in watts.
    heat: f64,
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
}

/// A sun the network's surfaces are lit by: its own copy, foreseeing the
/// same events as the world's, so that its light is the light the world's
/// sun gives at every moment.
#[derive(Debug)]
struct Lit {
    /// The copy.
    sun: Sun,
    /// The orbit's albedo, where its surfaces face the body it orbits.
    albedo: Option<Albedo>,
    /// The body's heat at the vehicle's distance, in watts a square metre;
    /// nought for a sun with no body.
    infrared: f64,
}

/// The sunlight a body reflects onto a face looking down at it, which is
/// strongest over the point beneath the Sun and nought on the night side:
/// a cosine of the orbit, cut off where it goes below nought, the cuts
/// foreseen as events.
#[derive(Debug)]
struct Albedo {
    /// Where round the orbit it is at simulated time nought, from the point
    /// beneath the Sun, in radians.
    angle: f64,
    /// Radians a second.
    omega: f64,
    /// What a face square to the body gets at the point beneath the Sun,
    /// in watts a square metre: the Sun's flux, the body's albedo and the
    /// cosine of the beta angle.
    peak: f64,
    /// Whether it is on the day side, held to the next cut.
    on: bool,
    /// When it next crosses.
    next: f64,
}

impl Albedo {
    /// The next moment after one at which it crosses the line between day
    /// and night beneath it.
    ///
    /// # Arguments
    ///
    /// * `t` - Simulated seconds.
    ///
    /// # Returns
    ///
    /// Simulated seconds, after `t`.
    fn next_after(&self, t: f64) -> f64 {
        let now = (self.angle + self.omega * t).rem_euclid(TAU);
        let mut next = f64::INFINITY;
        for cut in [PI / 2.0, 3.0 * PI / 2.0] {
            let ahead = (cut - now).rem_euclid(TAU) / self.omega;
            // A cut just passed, found again a rounding error after itself,
            // is not another.
            let ahead = if ahead * self.omega < 1e-9 {
                ahead + TAU / self.omega
            } else {
                ahead
            };
            next = next.min(t + ahead);
        }
        next
    }

    /// Sets where it is from a moment to its next cut.
    ///
    /// # Arguments
    ///
    /// * `at` - Simulated seconds: now.
    fn from(&mut self, at: f64) {
        self.next = self.next_after(at);
        let middle = self.angle + self.omega * (at + self.next) / 2.0;
        self.on = middle.cos() > 0.0;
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
    /// The drive's constant part, mode by mode.
    f: Vec<f64>,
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
                    // What fraction of the face's sky the body fills: as
                    // stated, or the whole disc below a face looking
                    // straight down.
                    let view = match (surface.facing, sun) {
                        (Facing::Nadir, Some(s)) => {
                            surface.view_factor.unwrap_or_else(|| {
                                let orbit = sun_figures(model, &suns[s].0)
                                    .orbit
                                    .expect("the model's check: an orbit");
                                let r = orbit.radius
                                    / (orbit.radius + orbit.altitude);
                                r * r
                            })
                        }
                        _ => 0.0,
                    };
                    faces.push(Face {
                        name: component.name.clone(),
                        mass: i,
                        facing: surface.facing,
                        sun,
                        absorbs: surface.absorptivity * surface.area,
                        infrared: surface.emissivity * surface.area * view,
                        albedo: surface.absorptivity * surface.area * view,
                        returned: 3.0 * radiates * tr.powi(4),
                        reference: tr,
                        warned: false,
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
            f: vec![0.0; n],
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

    /// Works out what drives it over an interval beginning now: the
    /// constant part and the sinusoids, mass by mass and then mode by mode,
    /// into its fixed room.
    fn drive(&mut self) {
        let n = self.masses.len();
        let w = self.omegas.len();
        self.qc.fill(0.0);
        self.qs.fill(0.0);
        for (i, mass) in self.masses.iter().enumerate() {
            self.q[i] = mass.heat
                + mass.surroundings * (mass.environment + mass.wandered);
            if mass.swing > 0.0 && mass.surroundings > 0.0 {
                let j = slot(&self.omegas, mass.omega);
                self.qs[j * n + i] += mass.surroundings * mass.swing;
            }
        }
        for face in &self.faces {
            let i = face.mass;
            self.q[i] += face.returned;
            let Some(s) = face.sun else { continue };
            let lit = &self.suns[s];
            let flux = |terminal| SOLAR_CONSTANT * lit.sun.output(terminal);
            match face.facing {
                Facing::Sun => self.q[i] += face.absorbs * flux(LIGHT),
                Facing::Level => self.q[i] += face.absorbs * flux(OVERHEAD),
                Facing::Nadir => {
                    self.q[i] += face.infrared * lit.infrared;
                    if let Some(albedo) = &lit.albedo {
                        if albedo.on {
                            // peak cos(angle + ωt), as a cosine and a sine.
                            let j = slot(&self.omegas, albedo.omega);
                            let gets = face.albedo * albedo.peak;
                            self.qc[j * n + i] += gets * albedo.angle.cos();
                            self.qs[j * n + i] -= gets * albedo.angle.sin();
                        }
                    }
                }
                Facing::Space | Facing::Face(..) => {}
            }
        }
        for k in 0..n {
            let mut f = 0.0;
            for i in 0..n {
                f += self.v[i * n + k] * self.root[i] * self.q[i];
            }
            self.f[k] = f;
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
        self.drive();
        let n = self.masses.len();
        for k in 0..n {
            let lambda = self.lambda[k];
            let (f0, mut y) = (self.f[k], self.y[k]);
            if lambda < STILL {
                // Stores heat and loses none: the drive's integral.
                y += f0 * dt;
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
                    let mut p = f0 / lambda;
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
            .flatten()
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
                if albedo.next <= at + 1e-9 {
                    albedo.from(at);
                }
            }
        }
    }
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
        if !omegas.contains(&omega) {
            omegas.push(omega);
        }
        // The orbit's sunlight begins at the start of its sunlit arc, which
        // is centred on the point beneath the Sun.
        let angle = -PI * (1.0 - figures.eclipse) + TAU * figures.start;
        let mut albedo = Albedo {
            angle,
            omega,
            peak: SOLAR_CONSTANT
                * figures.light
                * body.albedo
                * orbit.beta.cos(),
            on: false,
            next: 0.0,
        };
        albedo.from(0.0);
        albedo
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
        locked(&self.shared).masses[self.place].heat =
            heat_of(&self.figures, inputs);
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
