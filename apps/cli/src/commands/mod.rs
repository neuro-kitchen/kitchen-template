//! One module per command, each with its own arguments.

pub mod doctor;
pub mod pipeline;
pub mod run;
pub mod serve;
pub mod session;
{%- if gpu %}

use {{px}}_core::compute::ComputeTarget;

/// The runtime asked for (checked), else the first usable one.
pub fn target(runtime: Option<&str>) -> anyhow::Result<ComputeTarget> {
    Ok(match runtime {
        Some(name) => ComputeTarget::parse(name)?.checked()?,
        None => ComputeTarget::from_env()?,
    })
}
{%- endif %}

/// A pipeline from a .json file (kitchen's pipeline format, `{{px}} pipeline --schema`).
pub fn read_pipeline(path: &std::path::Path) -> anyhow::Result<kitchen_contract::Pipeline> {
    let text = std::fs::read_to_string(path).map_err(|e| anyhow::anyhow!("{}: {e}", path.display()))?;
    serde_json::from_str(&text).map_err(|e| anyhow::anyhow!("{}: {e}", path.display()))
}
