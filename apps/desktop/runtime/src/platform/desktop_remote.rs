//! Paired servers, from the desktop: kitchen-server's `remotes` (kept in
//! `~/.config/{{px}}/servers/`), each a [`Runtime`](kitchen_client::Runtime) once connected.

use std::sync::Arc;

pub use kitchen_server::remotes::PairedServer;

/// The servers this computer paired with.
pub fn paired_servers() -> Vec<PairedServer> {
    PairedServer::all()
}

/// The runtime of paired server `server`, or why it could not be reached.
pub fn connect(server: &PairedServer) -> Result<crate::ProjectRuntime, String> {
    Ok(Arc::new(server.connect()?))
}
