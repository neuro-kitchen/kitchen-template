//! One module per command, each with its own arguments.

pub mod doctor;
pub mod run;
pub mod session;
pub mod spec;

{%- if gpu %}
use {{px}}::core::compute::ComputeTarget;

/// The runtime asked for (checked), else the first usable one.
pub fn target(runtime: Option<&str>) -> anyhow::Result<ComputeTarget> {
    Ok(match runtime {
        Some(name) => ComputeTarget::parse(name)?.checked()?,
        None => ComputeTarget::from_env()?,
    })
}
{%- endif %}

/// `{{px}} mcp`: the agents' tools over stdio until the client goes away.
pub fn mcp() -> anyhow::Result<()> {
    let runtime = tokio::runtime::Runtime::new()?;
    runtime.block_on({{px}}_mcp::serve_stdio()).map_err(anyhow::Error::msg)
}
