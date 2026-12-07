//! The Pipeline workspace is kitchen's (`kitchen-pipeline`): canvas, inspector, toolbar, undo.
//! {{px}} gives it a host ([`PxHost`]): its catalog, and what a run and an edit do.

mod host;

pub use host::PxHost;
