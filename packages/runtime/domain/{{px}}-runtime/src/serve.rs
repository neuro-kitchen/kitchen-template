//! {{px}}'s runtime served (docs: Binding to kitchen, step 6): the same [`Local`](kitchen_client::Local)
//! behind kitchen-server, with its own certificate authority in `<folder>/.{{px}}/authority`;
//! clients pair with a one-time code, then come back with a token.

use std::net::SocketAddr;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use kitchen_client::Runtime;
use kitchen_network::auth::Authority;
use kitchen_network::pair::Permission;
use kitchen_server::{Http, Server, ServerOptions};
{%- if gpu %}
use {{px}}_core::compute::ComputeTarget;
{%- endif %}

/// How {{px}}'s runtime is served.
#[derive(Debug, Clone)]
pub struct ServeOptions {
    /// The folder: its sources and its store (`.{{px}}/`).
    pub folder: PathBuf,
    /// The UDP address, and the TCP one of the fallback (port 0: any free port).
    pub bind: SocketAddr,
    /// The names it is reached by (put in its certificate).
    pub names: Vec<String>,
    /// Its name, told to callers.
    pub server_name: String,
    /// A folder of pages served on TCP (the app's web build, `apps/desktop/web/dist`).
    pub web_root: Option<PathBuf>,
    /// Compute threads.
    pub workers: usize,
}

impl ServeOptions {
    /// `folder` on this computer only, on any free port.
    pub fn loopback(folder: impl Into<PathBuf>) -> Self {
        Self {
            folder: folder.into(),
            bind: SocketAddr::from(([127, 0, 0, 1], 0)),
            names: Vec::new(),
            server_name: crate::APP.into(),
            web_root: None,
            workers: 1,
        }
    }
}

/// The server's authority for `folder` (made on first use).
pub fn authority(folder: &Path) -> Result<Arc<Authority>, String> {
    crate::init();
    let dir = folder.join(".{{px}}").join("authority");
    Authority::open_or_create(&dir).map(Arc::new).map_err(|e| format!("{}: {e}", dir.display()))
}

/// {{px}}'s runtime for `options.folder`, bound (call from within a Tokio runtime), and its
/// authority.
{%- if gpu %}
pub fn bind(options: &ServeOptions, target: ComputeTarget) -> Result<(Server, Arc<Authority>), String> {
    crate::init();
    let local = crate::local(&options.folder, target, options.workers).map_err(|e| e.to_string())?;
{%- else %}
pub fn bind(options: &ServeOptions) -> Result<(Server, Arc<Authority>), String> {
    crate::init();
    let local = crate::local(&options.folder, options.workers).map_err(|e| e.to_string())?;
{%- endif %}
    let runtime: Arc<dyn Runtime> = Arc::new(local);
    let authority = authority(&options.folder)?;
    // Plain HTTP stays on this computer; on a network the fallback has the authority's TLS
    let http = if options.bind.ip().is_loopback() { Http::Plain } else { Http::Authority };
    let server_options = ServerOptions {
        bind: options.bind,
        names: options.names.clone(),
        server_name: options.server_name.clone(),
        http,
        web_root: options.web_root.clone(),
    };
    let server = Server::bind(server_options, authority.clone(), runtime).map_err(|e| e.to_string())?;
    Ok((server, authority))
}

/// A one-time pairing code for a new client of `authority`, with `permission` (`Control`: it may
/// run, not only read). A secret: shown on a terminal or written to a private file, never logged.
pub fn pairing_code(authority: &Authority, permission: Permission) -> Result<String, String> {
    authority.new_pairing_code(permission).map(|c| c.display()).map_err(|e| e.to_string())
}
