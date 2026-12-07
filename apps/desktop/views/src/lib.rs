//! The {{px}} app's views (MVVM, docs: Structure → MVVM): drawing only. Each screen owns its
//! view-model (`{{px}}-app-viewmodels`), calls it, and redraws; it never reaches the session or the
//! runtime itself.
//!
//! - [`app`]: the window's content, [`AppRoot`]: kitchen-shell's frame with {{px}}'s workspaces,
//!   commands and keys ([`app::setup`]).
//! - [`screens`]: one folder per screen, `screens/<s>/{mod, <s>_screen, components/}`.
//!
//! Desktop and page draw the same views; what differs is in `{{px}}-app-runtime::platform`.

pub mod app;
pub mod screens;

pub use app::AppRoot;
