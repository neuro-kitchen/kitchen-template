use cubecl::prelude::*;
use {{px}}_model::compute::element_position;

/// One unit per value, bound-checked: the grid covers at least `input.len()` units.
#[cube(launch)]
pub fn scale_kernel<F: Float + CubeElement + LaunchArg>(input: &[F], output: &mut [F], factor: F, offset: F) {
    let i = element_position();
    if i < input.len() {
        output[i] = input[i] * factor + offset;
    }
}
