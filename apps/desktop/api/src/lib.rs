//! What a {{px}} app plugin may use, and nothing else (docs: Structure → MVVM): a plugin depends on
//! this crate only, so the app's views and view-models change without breaking plugins.
//!
//! - [`plugin`]: the two traits a plugin implements: [`AppPlugin`] (its formats, a view-model
//!   side) and [`PanelPlugin`] (its panel, a view side), and their registration.
//! - [`commands`]: the ids of the app's commands, for a plugin's menu items and an agent.
//! - [`ui`]: the app's shared drawing pieces (a panel's frame), so plugins look like the app.

pub mod commands;
pub mod plugin;
pub mod ui;

pub use plugin::{AppPlugin, PanelPlugin, register};
pub use {{px}}_session::Document;
