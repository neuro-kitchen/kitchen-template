//! The {{px}} app's view-models (MVVM, docs: Structure → MVVM): each screen's state and commands,
//! with no drawing, so they are tested without a window and driven the same way by the command
//! line, an agent and a person. Views (`{{px}}-app-views`) draw them.
//!
//! - [`screens`]: one folder per screen, `screens/<s>/<s>_vm.rs`.
//! - [`plugin`]: how a domain adds its formats ([`plugin::AppPlugin`]); its panel is drawn by the
//!   views (`{{px}}_app_api::PanelPlugin`).
//!
//! Every change to the document is a `{{px}}_session::Command`: the same changes, recorded and
//! undoable, that the command line and an agent make. The runtime is `{{px}}-app-runtime`'s.

pub mod plugin;
pub mod screens;

pub use {{px}}_app_runtime as runtime;
