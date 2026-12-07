//! {{px}} {{domain}}: what makes {{px}} more than generic processing. A package of its own
//! (`packages/{{domain}}/`), on the core (`packages/{{px}}/`), never the other way round (docs:
//! Structure → Packages):
//!
//! | Part | Holds | Here |
//! |---|---|---|
//! | `lib/{{px}}-{{domain}}` | the field's algorithms, on `{{px}}-ops` | this crate |
//! | `domain/{{px}}-<name>` | its types and its ops for the pipeline (`Operation`s, as `{{px}}-pipeline`'s) | add when the first op comes |
//! | `<family>/<upstream>` | an upstream's code under its licence, run as a program from `tools/` | add with `[project.licenses]` in {{px}}.toml |
//!
//! The app shows it through `apps/desktop/plugins/{{domain}}`; Python through
//! `packages/python/bindings/{{px}}-py-{{domain}}`.

use {{px}}_ops::scale::Scale;

/// The gain of a calibrated channel: raw counts times `gain` (an example of a field algorithm
/// built on the core's ops: replace it).
pub fn calibrate(raw: &[f32], gain: f64) -> Vec<f32> {
    {{px}}_ops::scale::scale(raw, Scale { factor: gain, offset: 0.0 })
}

#[cfg(test)]
mod tests {
    #[test]
    fn calibration_is_a_gain() {
        assert_eq!(super::calibrate(&[1.0, 2.0], 0.5), [0.5, 1.0]);
    }
}
