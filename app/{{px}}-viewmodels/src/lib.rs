//! The {{px}} app's view-models (MVVM): each screen's state and commands, with no drawing, so
//! they are tested without a window. Views (`{{px}}-views`) draw them; the desktop and browser
//! builds put the two together.
//!
//! - [`workbench::Workbench`]: the open session, what it holds, apply and undo, the status line.
//! - [`plugin::AppPlugin`]: how a domain adds its formats and operations. Its panel is drawn by
//!   the views (`{{px}}_views::PanelPlugin`).
//!
//! This crate never names a domain crate (ARCHITECTURE.md: kitchen.toml puts the plugins above
//! it). Every change the workbench makes to the document is a `{{px}}_session::Command`: the
//! same changes, recorded and undoable, that the command line and an agent make.

pub mod plugin;
pub mod workbench;
