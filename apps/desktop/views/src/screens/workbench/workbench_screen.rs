//! The workbench's view: draws the [`Workbench`] view-model and passes changes to it.

use gpui_kit::component::v_flex;
use gpui_kit::{
    AnyElement, App, Context, FontWeight, IntoElement, ParentElement as _, Render, SharedString, Styled as _, Window, div, px,
};
use kitchen_contract::Pipeline;
use kitchen_ui::theme::{self, color};
use {{px}}_app_api::plugin::panels;
use {{px}}_app_api::ui::panel;
use {{px}}_app_viewmodels::runtime::ProjectRuntime;
use {{px}}_app_viewmodels::screens::workbench::Workbench;
use {{px}}_session::{Command, Document};

use super::components::{SignalViews, status_line};
use {{px}}_app_viewmodels::screens::workbench::first_signal;

pub struct WorkbenchScreen {
    model: Workbench,
    runtime: Option<ProjectRuntime>,
    /// The first source in kitchen's views (a time panel and a histogram), when it opens.
    signal: Option<SignalViews>,
}

impl WorkbenchScreen {
    pub fn new(document: Document, runtime: Option<ProjectRuntime>, _window: &mut Window, cx: &mut Context<Self>) -> Self {
        let mut model = Workbench::new(document);
        let signal = match first_signal(model.document()) {
            Ok(Some(data)) => Some(SignalViews::new(data, cx)),
            Ok(None) => None,
            Err(why) => {
                model.tell(format!("not shown: {why}"));
                None
            }
        };
        Self { model, runtime, signal }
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

    /// The Pipeline workspace's edit, kept in the session.
    pub fn set_pipeline(&mut self, pipeline: Pipeline, cx: &mut Context<Self>) {
        self.model.set_pipeline(pipeline);
        cx.notify();
    }

    /// Undoes through the view-model and redraws.
    pub fn undo(&mut self, cx: &mut Context<Self>) {
        self.model.undo();
        cx.notify();
    }

    /// The project's runtime, once there is one (a page connects after it opens).
    pub fn set_runtime(&mut self, runtime: Option<ProjectRuntime>, cx: &mut Context<Self>) {
        self.runtime = runtime;
        cx.notify();
    }

    /// Starts the pipeline on the project's runtime, off the UI thread; the status line says what
    /// happened, and `told` is given the same words.
    pub fn run(&mut self, told: impl FnOnce(String, &mut App) + 'static, cx: &mut Context<Self>) {
        let request = self.model.run_request().and_then(|r| match &self.runtime {
            Some(runtime) => Ok((r, runtime.clone())),
            None => Err("no runtime: open a folder, or connect to a server".into()),
        });
        let (request, runtime) = match request {
            Ok(r) => r,
            Err(why) => {
                self.model.started(&Err(why));
                told(self.model.status().to_string(), cx);
                cx.notify();
                return;
            }
        };
        let submitted = cx.background_executor().spawn(async move { request.submit(&runtime) });
        cx.spawn(async move |this, cx| {
            let result = submitted.await;
            let _ = this.update(cx, |this, cx| {
                this.model.started(&result);
                told(this.model.status().to_string(), cx);
                cx.notify();
            });
        })
        .detach();
    }
}

impl Render for WorkbenchScreen {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let summary = self.model.summary();
        let document = self.model.document().clone();
        let panels: Vec<AnyElement> = panels()
            .iter()
            .filter_map(|p| p.panel(&document, window, cx))
            .map(|(title, body)| panel(title, body))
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
            .children(self.signal.as_ref().map(SignalViews::element))
            .child(div().flex_1())
            .child(status_line(self.model.status()))
    }
}
