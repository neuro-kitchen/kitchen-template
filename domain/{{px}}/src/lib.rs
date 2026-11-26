//! {{description}}.
//!
//! The library in one crate: `{{px}}::core` (types, errors, the compute layer), `{{px}}::ops`
//! (operations), `{{px}}::io` (formats), `{{px}}::pipeline` (graphs of operations as data) and
//! `{{px}}::session` (the document the app, the CLI and agents edit).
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

pub use {{px}}_model as core;
pub use {{px}}_formats as io;
pub use {{px}}_ops as ops;
pub use {{px}}_pipeline as pipeline;
pub use {{px}}_session as session;

pub use {{px}}_model::init;
