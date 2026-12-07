//! Python bindings of the {{px}} library crates. Each module adds its functions to a submodule of
//! the `{{px}}._native` extension through [`register`]; the pure-Python package `{{px}}` arranges
//! them.

pub mod ops;
pub mod pipeline;
{%- if gpu %}
pub mod runtime;
{%- endif %}

use pyo3::prelude::*;

/// Adds the {% if gpu %}`runtime`, {% endif %}`ops` and `pipeline` submodules to the extension module `m`.
pub fn register(m: &Bound<'_, PyModule>) -> PyResult<()> {
    {{px}}::init();
    for (name, add) in [
{%- if gpu %}
        ("runtime", runtime::register as fn(&Bound<'_, PyModule>) -> PyResult<()>),
        ("ops", ops::register),
{%- else %}
        ("ops", ops::register as fn(&Bound<'_, PyModule>) -> PyResult<()>),
{%- endif %}
        ("pipeline", pipeline::register),
    ] {
        let sub = PyModule::new(m.py(), name)?;
        add(&sub)?;
        m.add_submodule(&sub)?;
    }
    Ok(())
}
