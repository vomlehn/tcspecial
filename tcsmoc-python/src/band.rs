//! `tcsprotocol._rust.band`: what a plot draws behind a thermostat's
//! readings, and the scale it draws them on, by `tcsmoc::band`.
//!
//! A thermostat's settings cross as a list of `(from, setpoint, half)`
//! tuples, oldest first, `from` the whole nanoseconds since the UNIX epoch
//! it was sent at or `None` for the configured one; Python keeps the list,
//! and the rules about it are the Rust's.

use pyo3::exceptions::PyValueError;
use pyo3::prelude::*;

use tcsmoc::band::{self, Scale, Setting, Settings};
use tcsprotocol::graph::Graph;

/// One setting as it crosses: when it was sent, its setpoint, its half
/// band.
type Crossing = (Option<u64>, f64, f64);

/// Settings from Python, as the Rust keeps them.
///
/// # Arguments
///
/// * `settings` - The settings, oldest first.
///
/// # Returns
///
/// The settings.
///
/// # Errors
///
/// `ValueError` for an empty list, which no thermostat has.
fn settings_of(settings: Vec<Crossing>) -> PyResult<Settings<u64>> {
    Settings::from_kept(settings.into_iter().map(|(from, setpoint, half)| {
        Setting {
            from,
            setpoint,
            half,
        }
    }))
    .ok_or_else(|| {
        PyValueError::new_err(
            "a thermostat's settings were empty: give at least the one it \
             was configured with, as (None, setpoint, half_band)",
        )
    })
}

/// A band's edges, from the top down: setpoint plus twice the half band,
/// plus once, minus once and minus twice.
///
/// # Arguments
///
/// * `setpoint` - The setpoint.
/// * `half`     - The half band.
///
/// # Returns
///
/// The four edges.
#[pyfunction]
fn edges(setpoint: f64, half: f64) -> (f64, f64, f64, f64) {
    let [a, b, c, d] = band::edges(setpoint, half);
    (a, b, c, d)
}

/// A thermostat's settings with one the ground sent kept, the oldest let
/// go past `SETTINGS`.
///
/// # Arguments
///
/// * `settings`  - Its settings, oldest first.
/// * `at`        - When it was sent, in nanoseconds since the epoch.
/// * `attribute` - What was set: `setpoint` or `half_band`.
/// * `value`     - Its new value.
///
/// # Returns
///
/// The settings now, or `None` where nothing drawn changed: another
/// attribute, a value that is not finite, or a half band of nought or less.
///
/// # Errors
///
/// `ValueError` for empty settings.
#[pyfunction]
fn record(
    settings: Vec<Crossing>,
    at: u64,
    attribute: &str,
    value: f64,
) -> PyResult<Option<Vec<Crossing>>> {
    let mut settings = settings_of(settings)?;
    if !settings.record(at, attribute, value) {
        return Ok(None);
    }
    Ok(Some(
        settings
            .iter()
            .map(|s| (s.from, s.setpoint, s.half))
            .collect(),
    ))
}

/// The stretch of time each setting held for within a plot, none past now.
///
/// # Arguments
///
/// * `settings` - The settings, oldest first.
/// * `left`     - The plot's left edge, in nanoseconds since the epoch.
/// * `now`      - The time it is drawn at.
///
/// # Returns
///
/// Each stretch drawn, as `(start, end, setpoint, half)`.
///
/// # Errors
///
/// `ValueError` for empty settings.
#[pyfunction]
fn pieces(
    settings: Vec<Crossing>,
    left: u64,
    now: u64,
) -> PyResult<Vec<(u64, u64, f64, f64)>> {
    let settings = settings_of(settings)?;
    let mut out = Vec::new();
    settings.pieces(left, now, |start, end, s| {
        out.push((start, end, s.setpoint, s.half))
    });
    Ok(out)
}

/// Which thermostat's band is drawn behind a panel: the highest setpoint's.
///
/// # Arguments
///
/// * `setpoints` - The setpoint of each thermostat reading the panel's
///                 unit.
///
/// # Returns
///
/// The chosen one's place in the list, or `None` for an empty list.
#[pyfunction]
fn chosen(setpoints: Vec<f64>) -> Option<usize> {
    band::chosen(setpoints.into_iter().enumerate())
}

/// A panel's scale, and its ticks.
///
/// # Arguments
///
/// * `low`   - The lowest value it must show.
/// * `high`  - The highest.
/// * `steps` - The most steps between ticks there is room for.
///
/// # Returns
///
/// The value at the top, the value at the bottom, and each tick from the
/// top down as its value and the text it is written as.
#[pyfunction]
fn scale(low: f64, high: f64, steps: usize) -> (f64, f64, Vec<(f64, String)>) {
    let scale = Scale::of(low, high, steps);
    let places = scale.places();
    let ticks = (0..=scale.steps())
        .map(|k| {
            let value = scale.tick(k);
            (value, format!("{value:.places$}"))
        })
        .collect();
    (scale.top, scale.bottom, ticks)
}

/// Every thermostat a configuration has, as its plot draws it, in order of
/// name.
///
/// # Arguments
///
/// * `path` - The configuration file.
///
/// # Returns
///
/// Each as `(name, unit, setpoint, half)`, the unit as a file writes it:
/// `K`, or `ratio`.
///
/// # Errors
///
/// `ValueError`, saying why, for a configuration that does not read.
#[pyfunction]
fn thermostats(path: &str) -> PyResult<Vec<(String, String, f64, f64)>> {
    let graph = Graph::load(path)
        .map_err(|why| PyValueError::new_err(why.to_string()))?;
    Ok(band::thermostats(&graph)
        .into_iter()
        .map(|t| (t.name, t.unit.symbol().to_string(), t.setpoint, t.half))
        .collect())
}

/// Makes `tcsprotocol._rust.band`.
///
/// # Arguments
///
/// * `py` - The interpreter.
///
/// # Returns
///
/// The submodule.
///
/// # Errors
///
/// A Python error if anything cannot be added to it.
pub fn module(py: Python<'_>) -> PyResult<Bound<'_, PyModule>> {
    let module = PyModule::new(py, "band")?;
    module.add_function(wrap_pyfunction!(edges, &module)?)?;
    module.add_function(wrap_pyfunction!(record, &module)?)?;
    module.add_function(wrap_pyfunction!(pieces, &module)?)?;
    module.add_function(wrap_pyfunction!(chosen, &module)?)?;
    module.add_function(wrap_pyfunction!(scale, &module)?)?;
    module.add_function(wrap_pyfunction!(thermostats, &module)?)?;
    module.add("SETTINGS", band::SETTINGS)?;
    Ok(module)
}
