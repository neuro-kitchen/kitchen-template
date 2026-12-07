//! {{description}}.
//!
//! The library in one crate, for a notebook or another Rust project: `{{px}}::core` (types,
//! errors, the compute layer) and `{{px}}::ops` (operations). A `lib` crate (docs: Structure →
//! Packages): it sees only the other `lib` crates; the formats, the pipeline, the session and the
//! runtime are `domain` crates above it.
//!
//! ```no_run
//! {{px}}::init();
{%- if gpu %}
//! let target = {{px}}::core::compute::ComputeTarget::from_env().expect("a runtime");
//! println!("running on {target}");
{%- else %}
//! let scaled = {{px}}::ops::scale::scale(&[1.0f32, 2.0], {{px}}::ops::scale::Scale { factor: 2.0, offset: 0.0 });
//! assert_eq!(scaled, [2.0, 4.0]);
{%- endif %}
//! ```

pub use {{px}}_core as core;
pub use {{px}}_ops as ops;

pub use {{px}}_core::init;
