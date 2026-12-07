//! The session's first source as the signal the workbench's views draw: read whole up to
//! [`MAX_VALUES`] (longer recordings are read through kitchen-scene-store's pyramids instead),
//! each row of a 2-D source a channel.

use std::path::Path;

use {{px}}_session::Document;

use crate::plugin::formats;

/// The most values read for the views.
pub const MAX_VALUES: usize = 1 << 24;

/// A signal in memory, channel-major.
#[derive(Clone, Debug, PartialEq)]
pub struct SignalData {
    pub name: String,
    pub channels: usize,
    pub samples: Vec<f32>,
    /// Samples per second (1 when the source does not say: the time axis counts samples).
    pub rate: f64,
}

impl SignalData {
    /// Samples per channel.
    pub fn len(&self) -> usize {
        self.samples.len() / self.channels.max(1)
    }

    pub fn is_empty(&self) -> bool {
        self.samples.is_empty()
    }

    /// Channel `c`'s samples.
    pub fn channel(&self, c: usize) -> &[f32] {
        let n = self.len();
        &self.samples[c * n..(c + 1) * n]
    }
}

/// The first source of `document`, when it has one and it opens; why not otherwise.
pub fn first_signal(document: &Document) -> Result<Option<SignalData>, String> {
    let Some(path) = document.sources.first() else { return Ok(None) };
    let mut source = formats().open(Path::new(path), None).map_err(|e| format!("{path}: {e}"))?;
    let dims = source.shape().dims.clone();
    let total = dims.iter().product::<usize>();
    if total == 0 {
        return Ok(None);
    }
    if total > MAX_VALUES {
        return Err(format!("{path}: {total} values, more than the workbench reads at once ({MAX_VALUES})"));
    }
    // Rows are channels; a 1-D source is one channel
    let channels = if dims.len() >= 2 { dims[0] } else { 1 };
    let samples = source.read(0, total).map_err(|e| format!("{path}: {e}"))?;
    let name = Path::new(path).file_name().map_or(path.clone(), |n| n.to_string_lossy().into_owned());
    Ok(Some(SignalData { name, channels, samples, rate: 1.0 }))
}
