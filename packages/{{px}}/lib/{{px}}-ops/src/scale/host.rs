//! The CPU reference of `scale`: plain, readable, the truth the device is tested against{% if gpu %},
//! and what runs where there is no device{% endif %}.

use num_traits::Float;

use super::Scale;

/// `input · factor + offset` for every value (any shape: element-wise), in `F`'s precision.
pub fn scale<F: Float>(input: &[F], params: Scale) -> Vec<F> {
    let factor = F::from(params.factor).expect("a finite factor");
    let offset = F::from(params.offset).expect("a finite offset");
    input.iter().map(|&x| x * factor + offset).collect()
}
