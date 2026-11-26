//! Core types of {{px}}: what every other crate shares, and nothing domain-specific.
//!
{%- if gpu %}
//! - [`Shape`]: the base data's dimensions, checked against the device's 32-bit index range.
//! - [`CoreError`] / [`CoreResult`]: the error every crate's own error wraps.
//! - [`compute`]: the neuro-kitchen compute layer (`kitchen-compute`), re-exported, so crates write
//!   `{{px}}_model::compute::LaunchGeometry` and never depend on kitchen-compute themselves.
//! - [`init`]: called first by every front end (CLI, app, Python module, web worker).
{%- else %}
//! - [`Shape`]: the base data's dimensions.
//! - [`CoreError`] / [`CoreResult`]: the error every crate's own error wraps.
//! - [`init`]: called first by every front end (CLI, app, Python module, web worker).
{%- endif %}
//!
//! Keep it small: a concept belongs here only when every layer above needs it. Domain concepts go
//! to `{{px}}-{{domain}}`, formats to `{{px}}-formats` (ARCHITECTURE.md).

mod error;
mod shape;

pub use error::{CoreError, CoreResult};
pub use shape::Shape;
{%- if gpu %}

/// The compute layer: runtime choice ([`compute::ComputeTarget`]), device lifetime, launch
/// geometry, autotune and pinning. See `kitchen-compute`.
pub mod compute {
    pub use kitchen_compute::*;
}

/// The prefix of {{px}}'s environment variables: `{{PX}}_RUNTIME`, `{{PX}}_TEST_RUNTIMES`,
/// `{{PX}}_KERNEL_CACHE`, `{{PX}}_CACHE_DIR`.
pub const ENV_PREFIX: &str = "{{PX}}";

/// Start-up of every front end, before anything else: the compute layer reads `{{PX}}_*`.
/// Harmless to call again.
///
/// # Panics
/// If another project set a different prefix first in this process (two projects' Python modules
/// in one interpreter): its variables would silently be read under the wrong name.
pub fn init() {
    assert!(
        kitchen_compute::set_env_prefix(ENV_PREFIX),
        "the compute layer already reads {}_* variables: one neuro-kitchen project per process",
        kitchen_compute::env_prefix()
    );
}
{%- else %}

/// The prefix of {{px}}'s environment variables (`{{PX}}_*`).
pub const ENV_PREFIX: &str = "{{PX}}";

/// Start-up of every front end, before anything else: what the whole program needs set up once.
/// Nothing yet; front ends call it so adding something later reaches all of them.
pub fn init() {}
{%- endif %}
