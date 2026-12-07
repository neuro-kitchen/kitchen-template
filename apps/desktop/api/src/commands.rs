//! The ids of the app's commands (kitchen-shell's `Registry`): the same id runs a command from a
//! menu, a key, the command palette, the command line and an agent.

/// Undoes the last change to the session.
pub const UNDO: &str = "session.undo";
/// Runs the session's pipeline on the project's runtime.
pub const RUN: &str = "pipeline.run";
