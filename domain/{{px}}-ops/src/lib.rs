{%- if gpu -%}
//! {{px}} operations. One concept per module; each module holds its launcher (`execute_*`, host
//! side: sizes, geometry, launch) in `mod.rs` and its `#[cube]` kernels in `kernels.rs` beside it.
//! Every operation has a test in `tests/it/` that compares it with a host reference on every
//! compiled-in runtime.
//!
//! New operation: `cargo xtask new-op <name>` (writes the three files and registers them below).
//!
//! Launchers take a CubeCL `Client` and device handles; they never inspect or special-case the
//! device. Launch sizes come from `{{px}}_model::compute::LaunchGeometry`, never from constants.

mod element;
mod error;

pub use element::{Element, cast};
pub use error::{OpsError, OpsResult};
{%- else -%}
//! {{px}} operations, on the host. One concept per module (`mod.rs`); every operation has a test
//! in `tests/it/` that compares it with a reference (a direct computation, or SciPy's /
//! statsmodels' results kept as fixtures).
//!
//! New operation: `cargo xtask new-op <name>` (writes the two files and registers them below).
//!
//! Every parameter has a visible default (a `Default` impl), never a constant inside a function.

mod error;

pub use error::{OpsError, OpsResult};
{%- endif %}

pub mod scale;
// xtask new-op: modules are registered above this line
