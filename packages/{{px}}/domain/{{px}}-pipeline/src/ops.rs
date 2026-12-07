//! One [`Operation`] per op: its description ([`OpSpec`]), and its run on one piece.

use std::collections::BTreeMap;

use kitchen_contract::{OpSpec, ParamSpec, PortSpec};
use kitchen_engine::{Call, Operation};
{%- if gpu %}
use cubecl::prelude::*;
use {{px}}_core::compute::ComputeTarget;
{%- endif %}
use {{px}}_data::{Recording, SIGNAL, Value};
use {{px}}_ops::scale;

/// `scale`'s description: one signal in, one out, `factor` and `offset`; element-wise, so no
/// margin.
pub fn scale_spec() -> OpSpec {
    OpSpec::new("{{px}}:scale", "Scale")
        .family("Basics")
        .summary("x · factor + offset, value by value (gain calibration, unit conversion)")
        .input(PortSpec::new("signal", SIGNAL))
        .output(PortSpec::new("signal", SIGNAL))
        .param(ParamSpec::number("factor", 1.0))
        .param(ParamSpec::number("offset", 0.0))
}

/// `scale` as the engine runs it.
pub struct Scale {
    spec: OpSpec,
{%- if gpu %}
    target: ComputeTarget,
{%- endif %}
}

impl Scale {
{%- if gpu %}
    /// Running on `target`'s device.
    pub fn new(target: ComputeTarget) -> Self {
        Self { spec: scale_spec(), target }
    }
{%- else %}
    pub fn new() -> Self {
        Self { spec: scale_spec() }
    }
{%- endif %}
}
{%- unless gpu %}

impl Default for Scale {
    fn default() -> Self {
        Self::new()
    }
}
{%- endunless %}

impl Operation<Recording> for Scale {
    fn spec(&self) -> &OpSpec {
        &self.spec
    }

    fn run(&self, mut call: Call<'_, Recording>) -> Result<BTreeMap<String, Value>, String> {
        let params = scale::Scale { factor: call.number("factor")?, offset: call.number("offset")? };
        let x = call.take("signal")?.into_signal();
{%- if gpu %}
        // One piece on the device: upload, launch, read back. A project whose ops chain keeps the
        // piece on the device between them ({{px}}-data: Value)
        let client = self.target.client().map_err(|e| e.to_string())?;
        let input = client.create_from_slice(f32::as_bytes(&x));
        let output = client.empty(x.len() * size_of::<f32>());
        scale::execute_scale::<f32>(&client, &input, &output, x.len(), params);
        let y = f32::from_bytes(&client.read_one_unchecked(output)).to_vec();
{%- else %}
        let y = scale::scale(&x, params);
{%- endif %}
        Ok(BTreeMap::from([("signal".to_string(), Value::Signal(y))]))
    }
}
