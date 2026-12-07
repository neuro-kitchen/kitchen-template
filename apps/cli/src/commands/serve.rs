//! `{{px}} serve` and `{{px}} clients`: a folder's runtime served by kitchen-server (WebTransport;
//! Connect, gRPC and gRPC-Web on TCP), and the clients paired with it.

use std::net::SocketAddr;
use std::path::PathBuf;

use clap::{Args, Subcommand};
use kitchen_network::pair::Permission;
use {{px}}_runtime::serve::{ServeOptions, authority, bind, pairing_code};

#[derive(Args, Debug)]
pub struct ServeArgs {
    /// The folder served: its files, and its store (`.{{px}}/`)
    #[arg(long, default_value = ".")]
    folder: PathBuf,
    /// The address (UDP for WebTransport, TCP for the fallback); 0.0.0.0 serves the network
    #[arg(long, default_value = "127.0.0.1:4433")]
    bind: SocketAddr,
    /// A name it is reached by (in its certificate); repeat for more
    #[arg(long = "name")]
    names: Vec<String>,
    /// The app's web build to serve on TCP (`apps/desktop/web/dist`)
    #[arg(long)]
    web: Option<PathBuf>,
    /// Compute threads
    #[arg(long, default_value_t = 1)]
    workers: usize,
    /// Show a one-time pairing code (on the terminal only; never logged)
    #[arg(long)]
    pair: bool,
}

{%- if gpu %}
pub fn run(args: ServeArgs, runtime: Option<&str>) -> anyhow::Result<()> {
    let target = super::target(runtime)?;
{%- else %}
pub fn run(args: ServeArgs) -> anyhow::Result<()> {
{%- endif %}
    let options = ServeOptions {
        folder: args.folder.clone(),
        bind: args.bind,
        names: args.names.clone(),
        server_name: "{{px}}".into(),
        web_root: args.web.clone(),
        workers: args.workers,
    };
    tokio::runtime::Runtime::new()?.block_on(async move {
{%- if gpu %}
        let (server, authority) = bind(&options, target).map_err(anyhow::Error::msg)?;
{%- else %}
        let (server, authority) = bind(&options).map_err(anyhow::Error::msg)?;
{%- endif %}
        let host = if args.bind.ip().is_unspecified() { "127.0.0.1".to_string() } else { args.bind.ip().to_string() };
        eprintln!("{{px}} runtime for {}", args.folder.display());
        eprintln!("  webtransport {}", server.url(&host)?);
        if let Some(http) = server.http_url(&host)? {
            eprintln!("  connect      {http}");
        }
        if args.pair {
            // A code is a secret: on the terminal itself only
            let code = pairing_code(&authority, Permission::Control).map_err(anyhow::Error::msg)?;
            kitchen_server::admin::show_secret(&format!("  pairing code {code} (once, 10 minutes)"), None)
                .map_err(anyhow::Error::msg)?;
        }
        server.run().await;
        Ok(())
    })
}

#[derive(Args, Debug)]
pub struct ClientsArgs {
    /// The folder whose runtime they are paired with
    #[arg(long, default_value = ".")]
    folder: PathBuf,
    #[command(subcommand)]
    action: Option<ClientsAction>,
}

#[derive(Subcommand, Debug)]
enum ClientsAction {
    /// Refuse a client from now on
    Revoke { name: String },
}

pub fn clients(args: ClientsArgs) -> anyhow::Result<()> {
    let authority = authority(&args.folder).map_err(anyhow::Error::msg)?;
    match args.action {
        None => {
            for c in authority.clients()? {
                let state = if c.active() { "active" } else { "revoked" };
                println!("{:<24} {:<8} {state}", c.name, c.permission.to_string());
            }
        }
        Some(ClientsAction::Revoke { name }) => {
            authority.revoke(&name)?;
            println!("{name}: revoked");
        }
    }
    Ok(())
}
