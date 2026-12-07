//! {{domain}} in the {{px}} app: a plugin, through `{{px}}-app-api` only (docs: Structure → MVVM).
//! The app's views and view-models never name this crate; the app builds register [`Plugin`].
//! Its pipeline ops are not here: they are the runtime's (`packages/{{domain}}/`), so a headless
//! run and a server have them too.

use gpui_kit::{AnyElement, App, IntoElement as _, ParentElement as _, SharedString, Styled as _, Window, div};
use {{px}}_app_api::{AppPlugin, Document, PanelPlugin};

pub struct Plugin;

impl AppPlugin for Plugin {
    fn id(&self) -> &'static str {
        "{{domain}}"
    }

    fn name(&self) -> &'static str {
        "{{domain}}"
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
