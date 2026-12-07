//! The window's content: kitchen-shell's frame ([`Shell`]), holding {{px}}'s workspaces.

mod setup;

use gpui_kit::{Context, Entity, IntoElement, Render, Window};
use kitchen_shell::Shell;

pub use setup::workspaces;

use crate::screens::workbench::WorkbenchScreen;

/// The app: the frame and the workbench it shows first.
pub struct AppRoot {
    shell: Entity<Shell>,
    workbench: Entity<WorkbenchScreen>,
}

impl AppRoot {
    /// The workbench screen (for tests and the app's commands).
    pub fn workbench(&self) -> &Entity<WorkbenchScreen> {
        &self.workbench
    }
}

impl Render for AppRoot {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        self.shell.clone()
    }
}
