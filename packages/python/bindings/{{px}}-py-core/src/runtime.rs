//! Compute runtime choice from Python (`{{px}}.runtime`: `available`, `current`, `set`).
//!
//! One rule for every native call: an explicit `runtime=` argument, else the runtime chosen with
//! `{{px}}.runtime.set(...)`, else `{{PX}}_RUNTIME`, else the first usable runtime (GPUs first).

use std::sync::Mutex;

use pyo3::exceptions::PyValueError;
use pyo3::prelude::*;
use pyo3_stub_gen::derive::gen_stub_pyfunction;
use {{px}}::core::compute::ComputeTarget;

/// The runtime chosen with `set`, if any.
static SELECTED: Mutex<Option<ComputeTarget>> = Mutex::new(None);

fn parse(name: &str) -> PyResult<ComputeTarget> {
    ComputeTarget::parse(name).and_then(ComputeTarget::checked).map_err(|e| PyValueError::new_err(e.to_string()))
}

/// The runtime a call uses: `explicit` if given, else the chosen one, else the default.
pub fn target(explicit: Option<&str>) -> PyResult<ComputeTarget> {
    if let Some(name) = explicit {
        return parse(name);
    }
    if let Some(selected) = *SELECTED.lock().unwrap_or_else(|e| e.into_inner()) {
        return Ok(selected);
    }
    ComputeTarget::from_env().map_err(|e| PyValueError::new_err(e.to_string()))
}

/// A client for `target`'s default device, or why it could not be opened. CubeCL panics when a
/// compiled-in runtime has no device (wgpu without a GPU or Vulkan driver); the panic is caught so
/// Python gets an ordinary error naming the runtime and the way out, not a `PanicException`.
pub fn open_client(target: ComputeTarget) -> Result<cubecl::prelude::Client, String> {
    match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| target.client())) {
        Ok(Ok(client)) => Ok(client),
        Ok(Err(e)) => Err(e.to_string()),
        Err(_) => Err(format!(
            "could not open a {} device (no GPU or driver for it here?); choose another with {{px}}.runtime.set(...) or runtime=...",
            target.name()
        )),
    }
}

/// Names of the runtimes compiled into this build and usable here, GPUs first.
#[gen_stub_pyfunction(module = "{{px}}._native.runtime")]
#[pyfunction]
pub fn available() -> Vec<&'static str> {
    ComputeTarget::usable().into_iter().map(ComputeTarget::name).collect()
}

/// The runtime calls use when they pass no `runtime=`.
#[gen_stub_pyfunction(module = "{{px}}._native.runtime")]
#[pyfunction]
pub fn current() -> PyResult<&'static str> {
    target(None).map(ComputeTarget::name)
}

/// Chooses the runtime for calls that pass no `runtime=` (`None`: back to the default).
#[gen_stub_pyfunction(module = "{{px}}._native.runtime")]
#[pyfunction]
#[pyo3(signature = (name))]
pub fn set(name: Option<&str>) -> PyResult<()> {
    let chosen = name.map(parse).transpose()?;
    *SELECTED.lock().unwrap_or_else(|e| e.into_inner()) = chosen;
    Ok(())
}

pub fn register(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_function(wrap_pyfunction!(available, m)?)?;
    m.add_function(wrap_pyfunction!(current, m)?)?;
    m.add_function(wrap_pyfunction!(set, m)?)?;
    Ok(())
}
