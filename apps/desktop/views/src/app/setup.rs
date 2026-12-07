//! Building the app: the screens, the frame's workspaces, the commands and their keys.
//!
//! | Workspace | View | From |
//! |---|---|---|
//! | Workbench | [`WorkbenchScreen`] | this crate |
//! | Pipeline | `PipelineWorkspace`, on [`PxHost`](crate::screens::pipeline::PxHost) | kitchen-pipeline |
//!
//! Add a screen: its view-model in `{{px}}-app-viewmodels/src/screens/<s>/`, its view in
//! `screens/<s>/`, its workspace here.

use std::rc::Rc;

use gpui_kit::assets::IconName;
use gpui_kit::{AppContext as _, Context, Window};
use kitchen_pipeline::PipelineWorkspace;
use kitchen_shell::{CommandSpec, Registry, Shell, ShellSpec, WorkspaceSpec};
use {{px}}_app_api::commands;
use {{px}}_app_viewmodels::runtime::ProjectRuntime;
use {{px}}_session::Document;

use super::AppRoot;
use crate::screens::pipeline::PxHost;
use crate::screens::workbench::WorkbenchScreen;

/// The ids of the workspaces, in the title bar's order.
pub fn workspaces() -> [&'static str; 2] {
    ["workbench", "pipeline"]
}

impl AppRoot {
    /// The app on `document`, running on `runtime` (none: a page without a server, or a test).
    pub fn new(document: Document, runtime: Option<ProjectRuntime>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let workbench = cx.new(|cx| WorkbenchScreen::new(document, runtime, window, cx));
        // kitchen's Pipeline workspace, on the session's pipeline; its edits go back as commands
        let pipeline = {
            let first = workbench.read(cx).model().pipeline().clone();
            let host: Rc<dyn kitchen_pipeline::PipelineHost> = Rc::new(PxHost::new(workbench.downgrade()));
            cx.new(|cx| PipelineWorkspace::new(host, first, window, cx))
        };

        let registry = Registry::new(Vec::new());
        let w = workbench.downgrade();
        registry.add(CommandSpec::new(commands::UNDO, "Undo", IconName::Undo2, move |_, cx| {
            let _ = w.update(cx, |s, cx| s.undo(cx));
        }));
        let w = workbench.downgrade();
        registry.add(CommandSpec::new(commands::RUN, "Run the pipeline", IconName::Play, move |_, cx| {
            let _ = w.update(cx, |s, cx| s.run(|_, _| {}, cx));
        }));
        PipelineWorkspace::register(pipeline.downgrade(), &registry);

        let workspaces = vec![
            WorkspaceSpec::new("workbench", "Workbench", IconName::LayoutDashboard, workbench.clone())
                .hint("The open session"),
            WorkspaceSpec::pipeline(pipeline.clone()).menus(PipelineWorkspace::menu_specs()),
        ];
        let spec = ShellSpec::new("{{project-name}}", registry.clone(), workspaces);
        let shell = cx.new(|cx| Shell::new(spec, window, cx));
        for bad in kitchen_shell::keys::bind_commands(&registry, cx) {
            eprintln!("key binding: {bad}");
        }
        Self { shell, workbench }
    }
}
