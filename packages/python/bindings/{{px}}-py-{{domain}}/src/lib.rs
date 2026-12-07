//! `{{px}}.{{domain}}`: the field from Python, a submodule of the one extension.

use pyo3::prelude::*;
use pyo3_stub_gen::derive::gen_stub_pyfunction;

/// Raw counts times `gain` (`{{px}}_{{domain}}::calibrate`): an example of a field function
/// exposed to Python; replace it with the field's own.
#[gen_stub_pyfunction(module = "{{px}}._native.{{domain}}")]
#[pyfunction]
#[pyo3(signature = (raw, *, gain = 1.0))]
pub fn calibrate(raw: Vec<f32>, gain: f64) -> Vec<f32> {
    {{px}}_{{domain}}::calibrate(&raw, gain)
}

/// Adds the `{{domain}}` submodule to the extension module `m`.
pub fn register(m: &Bound<'_, PyModule>) -> PyResult<()> {
    let sub = PyModule::new(m.py(), "{{domain}}")?;
    sub.add_function(wrap_pyfunction!(calibrate, &sub)?)?;
    m.add_submodule(&sub)?;
    Ok(())
}
