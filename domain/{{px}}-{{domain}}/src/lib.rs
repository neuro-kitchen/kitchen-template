//! {{px}} {{domain}}: what makes {{px}} more than generic processing.
//!
//! The domain is built on the layers below (core, library, engine) and reaches the front ends only
//! through registration points, never by them naming its types:
//!
//! | Front end | Registration point | Here |
//! |---|---|---|
//! | formats (every front end) | `{{px}}_formats::Formats::register_first` | [`register_formats`] |
//! | pipelines (every front end) | `{{px}}_pipeline::run::Registry::register` | [`register_ops`] |
//! | the app | `{{px}}_viewmodels::AppPlugin` | `plugins/app/{{px}}-app-{{domain}}` |
//! | Python | a submodule of the one extension | `bindings/python/{{px}}-py-{{domain}}` |
//!
//! Domain types that grew into `{{px}}-model` in earlier projects (recordings and time in
//! dsp-kitchen) belong here.

use {{px}}_formats::Formats;

/// Adds the domain's file formats, before the generic ones (they are more specific).
pub fn register_formats(_formats: &mut Formats) {
    // formats.register_first(Box::new(MyFormat));
}

/// Adds the domain's pipeline operations.
#[cfg(feature = "run")]
pub fn register_ops(_registry: &mut {{px}}_pipeline::run::Registry) {
    // registry.register("my_op", run_my_op);
}
