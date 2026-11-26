//! What a domain plugin adds to the app's view-models. The core works on any data of the
//! project's base type; a plugin brings its domain (its panel is drawn by `{{px}}_views::PanelPlugin`):
//!
//! | Extension | The core asks | e.g. |
//! |---|---|---|
//! | [`AppPlugin::register_formats`] | which files it can open (before the generic formats) | a device's recording format |
//! | [`AppPlugin::register_ops`] | which pipeline operations it adds | spike detection, cell segmentation |
//! | `{{px}}_views::PanelPlugin::panel` | a panel of the workbench, for the open session | the domain's results |
//! | the session document | `views[i].plugins.<id>` (any JSON, the plugin's own) | a linked result file |
//!
//! Plugins are compiled in (Rust has no stable plugin ABI): the binary registers the ones it is
//! built with ([`register`]) before the app starts. Programs under another licence stay separate
//! processes a plugin runs (plugins/cli/); they are never linked.

use std::sync::{Arc, OnceLock};

use {{px}}_formats::Formats;
use {{px}}_pipeline::run::Registry;

pub trait AppPlugin: Send + Sync + 'static {
    /// Its key in the session document (`views[i].plugins.<id>`) and in logs.
    fn id(&self) -> &'static str;
    fn name(&self) -> &'static str;

    fn register_formats(&self, _formats: &mut Formats) {}

    fn register_ops(&self, _registry: &mut Registry) {}
}

static PLUGINS: OnceLock<Vec<Arc<dyn AppPlugin>>> = OnceLock::new();

/// Registers the plugins the app is built with (once, before it starts).
pub fn register(plugins: Vec<Arc<dyn AppPlugin>>) {
    if PLUGINS.set(plugins).is_err() {
        tracing::warn!("plugins are registered once");
    }
}

/// The registered plugins (none when [`register`] was not called: tests, a core-only build).
pub fn plugins() -> &'static [Arc<dyn AppPlugin>] {
    PLUGINS.get().map_or(&[], Vec::as_slice)
}

/// The formats the app opens files with: the plugins' first, then the generic ones.
pub fn formats() -> Formats {
    let mut formats = Formats::default();
    for plugin in plugins() {
        plugin.register_formats(&mut formats);
    }
    for format in Formats::builtin_list() {
        formats.register(format);
    }
    formats
}

/// The pipeline operations: the library's and the plugins'.
pub fn registry() -> Registry {
    let mut registry = Registry::builtin();
    for plugin in plugins() {
        plugin.register_ops(&mut registry);
    }
    registry
}
