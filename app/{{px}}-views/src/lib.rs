//! The {{px}} app's views (MVVM): drawing only. Each view owns its view-model
//! (`{{px}}-viewmodels`), calls it, and redraws; it never reaches the session or the pipeline
//! itself.
//!
//! - [`WorkbenchView`]: the open session, the plugins' panels, the status line.
//! - [`PanelPlugin`]: how a domain plugin draws its panel; [`register_panels`] once at start.

use std::sync::{Arc, OnceLock};

use gpui_kit::component::v_flex;
use gpui_kit::{
    AnyElement, App, Context, FontWeight, IntoElement, ParentElement as _, Render, SharedString, Styled as _, Window, div, px,
};
use kitchen_ui::theme::{self, color};
use {{px}}_session::{Command, Document};
use {{px}}_viewmodels::workbench::Workbench;

/// A domain plugin's panel in the workbench (its formats and operations are
/// `{{px}}_viewmodels::plugin::AppPlugin`).
pub trait PanelPlugin: Send + Sync + 'static {
    /// A panel for `document`: its title and body.
    fn panel(&self, document: &Document, window: &mut Window, cx: &mut App) -> Option<(&'static str, AnyElement)>;
}

static PANELS: OnceLock<Vec<Arc<dyn PanelPlugin>>> = OnceLock::new();

/// Registers the panels of the plugins the app is built with (once, before it starts).
pub fn register_panels(panels: Vec<Arc<dyn PanelPlugin>>) {
    let _ = PANELS.set(panels);
}

fn panels() -> &'static [Arc<dyn PanelPlugin>] {
    PANELS.get().map_or(&[], Vec::as_slice)
}

/// The window's content: draws the [`Workbench`] view-model.
pub struct WorkbenchView {
    model: Workbench,
}

impl WorkbenchView {
    pub fn new(document: Document, _window: &mut Window, _cx: &mut Context<Self>) -> Self {
        Self { model: Workbench::new(document) }
    }

    /// The view-model (for tests and the app's commands).
    pub fn model(&self) -> &Workbench {
        &self.model
    }

    /// Applies a change through the view-model and redraws.
    pub fn apply(&mut self, command: Command, cx: &mut Context<Self>) {
        self.model.apply(command);
        cx.notify();
    }

    /// Undoes through the view-model and redraws.
    pub fn undo(&mut self, cx: &mut Context<Self>) {
        self.model.undo();
        cx.notify();
    }
}

impl Render for WorkbenchView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let summary = self.model.summary();
        let document = self.model.document().clone();
        let panels: Vec<AnyElement> = panels()
            .iter()
            .filter_map(|p| p.panel(&document, window, cx))
            .map(|(title, body)| {
                v_flex()
                    .gap(px(theme::XS))
                    .child(div().text_xs().text_color(color::text_muted()).child(title))
                    .child(body)
                    .into_any_element()
            })
            .collect();
        v_flex()
            .size_full()
            .p(px(theme::LG))
            .gap(px(theme::MD))
            .bg(color::panel())
            .text_color(color::text())
            .child(div().font_weight(FontWeight::SEMIBOLD).child(SharedString::from(summary.name)))
            .child(div().text_xs().text_color(color::text_muted()).child(SharedString::from(summary.counts)))
            .children(panels)
            .child(div().flex_1())
            .child(div().text_xs().text_color(color::text_muted()).child(SharedString::from(self.model.status().to_string())))
    }
}
