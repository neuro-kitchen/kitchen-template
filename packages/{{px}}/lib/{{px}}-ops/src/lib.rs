{%- if gpu -%}
//! {{px}} operations, written once in CubeCL. One folder per op family (docs: Structure → Ops):
//! `mod.rs` (the public API), `host.rs` (the CPU reference), `device.rs` (the launch),
//! `kernels/<kernel>.rs` (one `#[cube]` function per file), and an optimized version in a file of
//! its own beside `device.rs`. Every family has a test in `tests/it/` that compares the device with
//! `host.rs` on every compiled-in runtime.
//!
//! A new family: `cargo xtask new-op <family> [name]` (writes the files and registers them below).
//!
//! Launchers take a CubeCL `Client` and device handles; they never inspect or special-case the
//! device. Launch sizes come from `{{px}}_core::compute::LaunchGeometry`, never from constants.

mod element;
mod error;

pub use element::{Element, cast};
pub use error::{OpsError, OpsResult};
{%- else -%}
//! {{px}} operations, on the host. One folder per op family (docs: Structure → Ops): `mod.rs`
//! (the public API) and `host.rs` (the operation); every family has a test in `tests/it/` that
//! compares it with a reference (a direct computation, or SciPy's / statsmodels' results kept as
//! fixtures).
//!
//! A new family: `cargo xtask new-op <family> [name]` (writes the files and registers them below).
//!
//! Every parameter has a visible default (a `Default` impl), never a constant inside a function.

mod error;

pub use error::{OpsError, OpsResult};
{%- endif %}

pub mod scale;
// xtask new-op: modules are registered above this line
