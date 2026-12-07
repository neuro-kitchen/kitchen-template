//! {{px}}'s model (kitchen's architecture: an app's domain, its Model in MVVM): what flows on an
//! edge of a pipeline ([`Value`], its types [`SIGNAL`]), and [`Recording`], the walk of a file in
//! pieces: kitchen-engine's [`Domain`](kitchen_engine::Domain) for {{px}}'s data.
//!
//! The engine never loads a file whole: it asks [`Recording`] for its pieces (windows of
//! `piece_len` values, with the margin each op asks for around them), reads each piece, runs every
//! node on it, and hands the outputs back to be trimmed to the piece and written. Outputs are new
//! files in the run's folder: the source is never written to.
//!
//! The values here are on the host (`Vec<f32>`). A project whose ops chain on the device keeps
//! device buffers in [`Value`] instead (lucem's image blocks, dsp-kitchen's windows), so a chain of
//! ops reads its input once and copies back only what is written.

mod recording;

pub use recording::Recording;

use kitchen_engine::PortType;

/// The type of a run of values, as the contract names it (a shared type: other apps' ops that
/// take a signal take this one).
pub const SIGNAL: &str = "signal";

/// The port types {{px}}'s data carries.
pub fn port_types() -> Vec<PortType> {
    vec![PortType::new(SIGNAL)]
}

/// What flows on an edge for one piece. Cloned when one output feeds several inputs.
#[derive(Debug, Clone, PartialEq)]
pub enum Value {
    /// Values in order (the piece's window, margin included until trimmed).
    Signal(Vec<f32>),
}

impl Value {
    /// The values of a signal.
    pub fn into_signal(self) -> Vec<f32> {
        match self {
            Value::Signal(values) => values,
        }
    }
}
