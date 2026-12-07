//! `{{px}}.pipeline`: pipelines (kitchen's format) from Python: the operations, a pipeline's
//! check, the format's JSON Schema. Running one is the runtime's (`{{px}} run`, the app, a server).

use kitchen_contract::Pipeline;
use pyo3::exceptions::PyValueError;
use pyo3::prelude::*;
use pyo3_stub_gen::derive::gen_stub_pyfunction;

/// The node ids of a pipeline (a JSON string) in the order they run; raises ValueError with every
/// problem when it cannot run.
#[gen_stub_pyfunction(module = "{{px}}._native.pipeline")]
#[pyfunction]
pub fn order(pipeline: &str) -> PyResult<Vec<String>> {
    let pipeline: Pipeline =
        serde_json::from_str(pipeline).map_err(|e| PyValueError::new_err(format!("not a pipeline: {e}")))?;
    match pipeline.check(&{{px}}_pipeline::catalog()) {
        Ok(plan) => Ok(plan.order),
        Err(problems) => {
            Err(PyValueError::new_err(problems.iter().map(|p| p.to_string()).collect::<Vec<_>>().join("; ")))
        }
    }
}

/// The operations (their ports and parameters), as a JSON string.
#[gen_stub_pyfunction(module = "{{px}}._native.pipeline")]
#[pyfunction]
pub fn ops() -> PyResult<String> {
    let catalog = {{px}}_pipeline::catalog();
    serde_json::to_string_pretty(&catalog.all().collect::<Vec<_>>()).map_err(|e| PyValueError::new_err(e.to_string()))
}

/// The JSON Schema of pipelines, as a JSON string.
#[gen_stub_pyfunction(module = "{{px}}._native.pipeline")]
#[pyfunction]
pub fn schema() -> PyResult<String> {
    serde_json::to_string_pretty(&schemars::schema_for!(Pipeline)).map_err(|e| PyValueError::new_err(e.to_string()))
}

pub fn register(m: &Bound<'_, PyModule>) -> PyResult<()> {
    m.add_function(wrap_pyfunction!(order, m)?)?;
    m.add_function(wrap_pyfunction!(ops, m)?)?;
    m.add_function(wrap_pyfunction!(schema, m)?)?;
    Ok(())
}
