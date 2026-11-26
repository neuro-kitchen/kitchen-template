//! `scale`: `y = x · factor + offset`, element-wise (gain calibration, unit conversion). The worked
//! example of the module layout `cargo xtask new-op` writes; replace or keep it.
{%- if gpu %}

mod kernels;

use cubecl::prelude::*;
use cubecl::server::Handle;
use {{px}}_model::compute::LaunchGeometry;

use crate::Element;

/// The parameters of [`execute_scale`], with their defaults visible (`Default`: the identity).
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

/// `output = input · factor + offset` over `len` values (any shape: element-wise). `input` and
/// `output` may be the same buffer.
pub fn execute_scale<F: Element>(client: &Client, input: &Handle, output: &Handle, len: usize, params: Scale) {
    let geom = LaunchGeometry::elementwise(client, len);
    // SAFETY: both buffers hold `len` values of `F` (the caller's contract)
    unsafe {
        kernels::scale_kernel::launch::<F>(
            client,
            geom.cube_count,
            geom.cube_dim,
            BufferArg::from_raw_parts(input.clone(), len),
            BufferArg::from_raw_parts(output.clone(), len),
            crate::cast::<F>(params.factor),
            crate::cast::<F>(params.offset),
        );
    }
}
{%- else %}

use num_traits::Float;

/// The parameters of [`scale`], with their defaults visible (`Default`: the identity).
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

/// `input · factor + offset` for every value (any shape: element-wise), in `F`'s precision.
pub fn scale<F: Float>(input: &[F], params: Scale) -> Vec<F> {
    let factor = F::from(params.factor).expect("a finite factor");
    let offset = F::from(params.offset).expect("a finite offset");
    input.iter().map(|&x| x * factor + offset).collect()
}
{%- endif %}
