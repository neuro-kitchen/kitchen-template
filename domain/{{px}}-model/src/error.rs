use thiserror::Error;

/// The error of {{px}}-model. Every crate's own error type wraps it
/// (`#[error(transparent)] Core(#[from] CoreError)`), so `?` works across the layers.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum CoreError {
{%- if gpu %}
    /// Choosing a runtime, or a buffer past the kernels' 32-bit index range.
    #[error(transparent)]
    Compute(#[from] kitchen_compute::ComputeError),
{%- endif %}
    /// A setting or argument that cannot work, said in words a user can act on.
    #[error("{0}")]
    InvalidConfig(String),
    /// Two shapes that must agree do not.
    #[error("shape mismatch: expected {expected:?}, got {got:?}")]
    ShapeMismatch { expected: Vec<usize>, got: Vec<usize> },
}

pub type CoreResult<T> = Result<T, CoreError>;
