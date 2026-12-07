//! What differs between the desktop and a browser tab, in one place (docs: Targets): each target's
//! file gives the same names, and the rest of the app has no `cfg` of its own for them.
//!
//! | | desktop | browser, served | browser, alone |
//! |---|---|---|---|
//! | threads | the system's | web workers | web workers |
//! | files | the disk, a file dialog | the server's | files the user picks |
//! | servers | paired servers (`desktop_remote`) | the page's own (`web_remote`) | none |
//! | compute | this computer's GPU or CPU | the server's | the engine worker |
//!
//! These files are near twins in every neuro-kitchen app: the next candidate to move into kitchen.

#[cfg(not(target_family = "wasm"))]
mod desktop;
#[cfg(not(target_family = "wasm"))]
mod desktop_remote;
#[cfg(target_family = "wasm")]
mod web;
#[cfg(target_family = "wasm")]
mod web_remote;

#[cfg(not(target_family = "wasm"))]
pub use desktop::*;
#[cfg(not(target_family = "wasm"))]
pub use desktop_remote::*;
#[cfg(target_family = "wasm")]
pub use web::*;
#[cfg(target_family = "wasm")]
pub use web_remote::*;
