use cubecl::prelude::*;
use num_traits::NumCast;

/// Element type of the kernels: a CubeCL float that also crosses to and from the host.
///
/// Kernels take `F: Float`; launchers take `F: Element` so they can size, upload and read buffers
/// of `F`. `f32` runs on every runtime; `f64` and `f16` only where the runtime supports them.
pub trait Element: Float + CubeElement + LaunchArg<RuntimeArg = Self> {}

impl<F: Float + CubeElement + LaunchArg<RuntimeArg = F>> Element for F {}

/// `value` as `F` (rounded to its precision).
pub fn cast<F: Element>(value: f64) -> F {
    <F as NumCast>::from(value).expect("finite value representable in the kernel float type")
}
