//! {{description}}.
//!
//! The library in one crate: `{{px}}::core` (types, errors, the compute layer), `{{px}}::ops`
//! (operations), `{{px}}::io` (formats), `{{px}}::pipeline` (graphs of operations as data) and
//! `{{px}}::session` (the document the app, the CLI and agents edit).
//!
//! ```no_run
//! {{px}}::init();
//! let target = {{px}}::core::compute::ComputeTarget::from_env().expect("a runtime");
//! println!("running on {target}");
//! ```

pub use {{px}}_core as core;
pub use {{px}}_io as io;
pub use {{px}}_ops as ops;
pub use {{px}}_pipeline as pipeline;
pub use {{px}}_session as session;

pub use {{px}}_core::init;
