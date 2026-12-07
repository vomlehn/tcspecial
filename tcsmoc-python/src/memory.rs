//! `tcsprotocol._rust.memory`: where tcspecial's memory is, as
//! `tcsmoc::memory::Breakdown` works it out from an answer to
//! QUERY_THREADS, for `python/tcsmoc/memory.py`.
//!
//! The answer crosses as Yamcs gives it: the process's memory as a
//! dictionary of the names `tcsmoc.yamcs_ground.query_threads` uses, and
//! each thread as a tuple of its role's label, its node and its stack and
//! built bytes.

use pyo3::exceptions::PyValueError;
use pyo3::prelude::*;

use tcsmoc::memory::{Breakdown, Part};
use tcsprotocol::{NodeId, ProcessMemory, ThreadRole, ThreadStack};

/// A thread as Python gives it: its role's label, its node, its stack and
/// what its node built.
type GivenThread = (String, u32, u32, u32);

/// What Python is handed: everything mapped; each part's name and size, in
/// the order they are shown; and each node's role label, node and built
/// bytes.
type Handed = (u64, Vec<(&'static str, u64)>, Vec<(&'static str, u32, u64)>);

/// Where tcspecial's memory is.
///
/// # Arguments
///
/// * `mapped`       - Everything mapped, in bytes.
/// * `code`         - The program's own file.
/// * `libraries`    - Every other file.
/// * `main_stack`   - The first thread's stack.
/// * `heap_in_use`  - What the allocator has handed out.
/// * `heap_free`    - What it holds free.
/// * `large_blocks` - What it mapped block by block.
/// * `threads`      - Every thread, as [`GivenThread`]s.
///
/// # Returns
///
/// What is mapped, the parts and what each node built: see [`Handed`].
///
/// # Errors
///
/// `ValueError` for a role label the mission database has not got.
#[pyfunction]
#[allow(clippy::too_many_arguments)]
fn breakdown(
    mapped: u64,
    code: u64,
    libraries: u64,
    main_stack: u64,
    heap_in_use: u64,
    heap_free: u64,
    large_blocks: u64,
    threads: Vec<GivenThread>,
) -> PyResult<Handed> {
    let memory = ProcessMemory {
        mapped,
        code,
        libraries,
        main_stack,
        heap_in_use,
        heap_free,
        large_blocks,
        ..ProcessMemory::default()
    };
    let threads = threads
        .into_iter()
        .map(|(label, node, stack, built)| {
            let role = ThreadRole::of_label(&label).ok_or_else(|| {
                PyValueError::new_err(format!(
                    "no thread role is labelled {label:?}: is the mission \
                     database tcspecial's link.xtce?"
                ))
            })?;
            Ok(ThreadStack {
                role,
                node: NodeId(node),
                stack,
                deepest: 0,
                built,
            })
        })
        .collect::<PyResult<Vec<_>>>()?;
    let b = Breakdown::of(&memory, &threads);
    let parts = Part::ALL
        .into_iter()
        .map(|part| (part.name(), b.part(part)))
        .collect();
    let built = b
        .built
        .iter()
        .map(|one| (one.role.as_str(), one.node.0, one.bytes))
        .collect();
    Ok((b.mapped, parts, built))
}

/// The submodule.
///
/// # Arguments
///
/// * `py` - The interpreter.
///
/// # Returns
///
/// `memory`, with [`breakdown`].
///
/// # Errors
///
/// Whatever making it gives.
pub fn module(py: Python<'_>) -> PyResult<Bound<'_, PyModule>> {
    let module = PyModule::new(py, "memory")?;
    module.add_function(wrap_pyfunction!(breakdown, &module)?)?;
    Ok(module)
}
