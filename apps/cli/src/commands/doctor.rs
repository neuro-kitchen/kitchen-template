//! `{{px}} doctor`: what this build can do here.
{%- if gpu %}

use {{px}}_core::compute::{ComputeTarget, env_name};
{%- endif %}

/// Version, the operations{% if gpu %}, and each compute runtime: compiled in, usable here, and its device{% endif %}.
pub fn run() -> anyhow::Result<()> {
    println!("{} {}", env!("CARGO_PKG_NAME"), env!("CARGO_PKG_VERSION"));
    let catalog = {{px}}_pipeline::catalog();
    println!("operations: {}", catalog.all().map(|o| o.id.as_str()).collect::<Vec<_>>().join(", "));
{%- if gpu %}
    println!("runtime variable: {}", env_name({{px}}_core::compute::env::RUNTIME));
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
{%- endif %}
    Ok(())
}
