{%- if gpu -%}
use {{px}}::core::compute::{ComputeTarget, env_name};

/// Version, and each runtime: compiled in, usable here, and its device.
pub fn run() -> anyhow::Result<()> {
    println!("{} {}", env!("CARGO_PKG_NAME"), env!("CARGO_PKG_VERSION"));
    println!("runtime variable: {}", env_name({{px}}::core::compute::env::RUNTIME));
    for target in ComputeTarget::ALL {
        let state = match target.checked() {
            Ok(_) => match target.client() {
                Ok(client) => format!("works: {}", client.name()),
                Err(e) => format!("does not start: {e}"),
            },
            Err(e) => e.to_string(),
        };
        println!("  {:<5} {state}", target.name());
    }
    match ComputeTarget::from_env() {
        Ok(target) => println!("default: {target}"),
        Err(e) => println!("default: none ({e})"),
    }
    Ok(())
}
{%- else -%}
use {{px}}::io::Formats;
use {{px}}::pipeline::run::Registry;

/// Version, the formats it reads, the operations its pipelines run.
pub fn run() -> anyhow::Result<()> {
    println!("{} {}", env!("CARGO_PKG_NAME"), env!("CARGO_PKG_VERSION"));
    let mut formats = Formats::builtin();
    {{px}}_{{domain}}::register_formats(&mut formats);
    println!("formats: {}", formats.names().join(", "));
    let mut registry = Registry::builtin();
    {{px}}_{{domain}}::register_ops(&mut registry);
    println!("operations: {}", registry.names().join(", "));
    Ok(())
}
{%- endif %}
