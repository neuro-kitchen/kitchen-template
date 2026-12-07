//! The workbench: the open session, what it holds, and its first source as a signal to view.

mod signal;
mod workbench_vm;

pub use signal::{MAX_VALUES, SignalData, first_signal};
pub use workbench_vm::{RunRequest, Summary, Workbench};
