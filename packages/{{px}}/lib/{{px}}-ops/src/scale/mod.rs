//! `scale`: `y = x · factor + offset`, element-wise (gain calibration, unit conversion). The worked
//! example of an op family (`cargo xtask new-op` writes the same shape; docs: Structure → Ops):
//!
//! - [`scale()`] (`host.rs`): the CPU reference, on slices.
{%- if gpu %}
//! - [`execute_scale`] (`device.rs`): the same on device buffers; its kernel is
//!   `kernels/scale.rs`.
//!
//! An optimized version goes in a new file beside `device.rs`, chosen by a variant here; never a
//! branch inside the original.
{%- endif %}
{%- if gpu %}

mod device;
{%- endif %}
mod host;
{%- if gpu %}
pub mod kernels;

pub use device::execute_scale;
{%- endif %}
pub use host::scale;

/// The parameters of `scale`, with their defaults visible (`Default`: the identity).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Scale {
    pub factor: f64,
    pub offset: f64,
}

impl Default for Scale {
    fn default() -> Self {
        Self { factor: 1.0, offset: 0.0 }
    }
}
