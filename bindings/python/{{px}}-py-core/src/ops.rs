{%- if gpu -%}
//! `{{px}}.ops`: operations on NumPy arrays, run on the device. Every parameter's default is in
//! the signature (the stub shows it), as in the Rust `Default`s.

use cubecl::prelude::*;
use numpy::{IntoPyArray, PyArrayDyn, PyArrayMethods as _, PyReadonlyArrayDyn, PyUntypedArrayMethods as _};
use pyo3::exceptions::PyRuntimeError;
use pyo3::prelude::*;
use pyo3_stub_gen::derive::gen_stub_pyfunction;
use {{px}}::ops::scale::{Scale, execute_scale};

use crate::runtime;

/// `x * factor + offset`, element-wise, on the device (float32; any shape).
#[gen_stub_pyfunction(module = "{{px}}._native.ops")]
#[pyfunction]
#[pyo3(signature = (x, *, factor = 1.0, offset = 0.0, runtime = None))]
pub fn scale<'py>(
    py: Python<'py>,
    x: PyReadonlyArrayDyn<'py, f32>,
    factor: f64,
    offset: f64,
    runtime: Option<&str>,
) -> PyResult<Bound<'py, PyArrayDyn<f32>>> {
    let shape = x.shape().to_vec();
    let values: Vec<f32> = x.as_array().iter().copied().collect();
    let target = runtime::target(runtime)?;
    let result = py
        .detach(move || -> Result<Vec<f32>, String> {
            let client = runtime::open_client(target)?;
            let input = client.create_from_slice(f32::as_bytes(&values));
            let output = client.empty(values.len() * size_of::<f32>());
            execute_scale::<f32>(&client, &input, &output, values.len(), Scale { factor, offset });
            Ok(f32::from_bytes(&client.read_one_unchecked(output)).to_vec())
        })
        .map_err(PyRuntimeError::new_err)?;
    result.into_pyarray(py).reshape(shape)
}

pub fn register(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_function(wrap_pyfunction!(scale, m)?)?;
    Ok(())
}
{%- else -%}
//! `{{px}}.ops`: operations on NumPy arrays. Every parameter's default is in the signature (the stub
//! shows it), as in the Rust `Default`s.

use numpy::{IntoPyArray, PyArrayDyn, PyArrayMethods as _, PyReadonlyArrayDyn, PyUntypedArrayMethods as _};
use pyo3::prelude::*;
use pyo3_stub_gen::derive::gen_stub_pyfunction;
use {{px}}::ops::scale::{Scale, scale as scale_values};

/// `x * factor + offset`, element-wise (float64; any shape).
#[gen_stub_pyfunction(module = "{{px}}._native.ops")]
#[pyfunction]
#[pyo3(signature = (x, *, factor = 1.0, offset = 0.0))]
pub fn scale<'py>(
    py: Python<'py>,
    x: PyReadonlyArrayDyn<'py, f64>,
    factor: f64,
    offset: f64,
) -> PyResult<Bound<'py, PyArrayDyn<f64>>> {
    let shape = x.shape().to_vec();
    let values: Vec<f64> = x.as_array().iter().copied().collect();
    let result = py.detach(move || scale_values(&values, Scale { factor, offset }));
    result.into_pyarray(py).reshape(shape)
}

pub fn register(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_function(wrap_pyfunction!(scale, m)?)?;
    Ok(())
}
{%- endif %}
