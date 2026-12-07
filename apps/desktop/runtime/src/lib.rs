//! The {{px}} app's runtime side (docs: Structure → MVVM): where the project's runtime is
//! ([`project_runtime`]: this computer's, or a paired server's), and what differs between the
//! desktop and a browser tab ([`platform`]). No drawing and no gpui: the view-models
//! (`{{px}}-app-viewmodels`) hold what this gives them.

pub mod platform;

use std::sync::Arc;

use kitchen_client::Runtime;

/// The runtime the app calls: the same trait in-process, on a paired server and in a page.
pub type ProjectRuntime = Arc<dyn Runtime>;

/// The runtime of `folder` on this computer (desktop), or why it could not start.
#[cfg(not(target_family = "wasm"))]
pub fn project_runtime(folder: &std::path::Path) -> Result<ProjectRuntime, String> {
{%- if gpu %}
    let target = {{px}}_core::compute::ComputeTarget::from_env().map_err(|e| e.to_string())?;
    let local = {{px}}_runtime::local(folder, target, platform::compute_workers()).map_err(|e| e.to_string())?;
{%- else %}
    let local = {{px}}_runtime::local(folder, platform::compute_workers()).map_err(|e| e.to_string())?;
{%- endif %}
    Ok(Arc::new(local))
}
