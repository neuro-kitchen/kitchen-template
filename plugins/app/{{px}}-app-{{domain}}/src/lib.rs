//! {{domain}} in the {{px}} app: the domain crate's formats and operations (a view-model
//! plugin, [`AppPlugin`]) and its panel (a view, [`PanelPlugin`]). The app's view-models and views
//! never name this crate; the app builds register it ([`Plugin`]) with both.

use gpui_kit::{AnyElement, App, IntoElement as _, ParentElement as _, SharedString, Styled as _, Window, div};
use {{px}}_viewmodels::plugin::AppPlugin;
use {{px}}_views::PanelPlugin;
use {{px}}_formats::Formats;
use {{px}}_pipeline::run::Registry;
use {{px}}_session::Document;

pub struct Plugin;

impl AppPlugin for Plugin {
    fn id(&self) -> &'static str {
        "{{domain}}"
    }

    fn name(&self) -> &'static str {
        "{{domain}}"
    }

    fn register_formats(&self, formats: &mut Formats) {
        {{px}}_{{domain}}::register_formats(formats);
    }

    fn register_ops(&self, registry: &mut Registry) {
        {{px}}_{{domain}}::register_ops(registry);
    }
}

impl PanelPlugin for Plugin {
    fn panel(&self, document: &Document, _window: &mut Window, _cx: &mut App) -> Option<(&'static str, AnyElement)> {
        // What this plugin keeps in the session: `views[i].plugins.{{domain}}`
        let views = document.views.iter().filter(|v| v.plugins.contains_key(AppPlugin::id(self))).count();
        let text = SharedString::from(format!("{views} of {} views carry {{domain}} data", document.views.len()));
        Some(("{{domain}}", div().text_xs().child(text).into_any_element()))
    }
}
