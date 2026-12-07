//! `{{px}}`: a thin command line over the library and the runtime. Each command lives in its own
//! module with its own arguments (`commands/`); this file only parses, dispatches, and ends the
//! process.

use clap::{Parser, Subcommand};
use {{px}}_cli::commands;

#[derive(Parser, Debug)]
#[command(name = "{{px}}", version, about = "{{description}}")]
struct Cli {
{%- if gpu %}
    /// Compute runtime: wgpu, cpu, cuda or hip, among those compiled in (default: the first usable,
    /// GPUs first; `doctor` shows which work on this machine)
    #[arg(long, global = true, env = "{{PX}}_RUNTIME")]
    runtime: Option<String>,
{%- endif %}

    /// Show debug logs
    #[arg(short, long, global = true)]
    verbose: bool,

    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand, Debug)]
enum Command {
{%- if gpu %}
    /// What this build can do here: version, runtimes, and whether each works on this machine
{%- else %}
    /// What this build can do: version and operations
{%- endif %}
    Doctor,
    /// Run a pipeline (.json) on files of a folder, on the folder's runtime (results in `.{{px}}/`)
    Run(commands::run::RunArgs),
    /// List the operations, check a pipeline, or print the pipeline format's JSON Schema
    Pipeline(commands::pipeline::PipelineArgs),
    /// Create, show or change a session document
    Session(commands::session::SessionArgs),
    /// Serve a folder's runtime to pages and paired computers (kitchen-server)
    Serve(commands::serve::ServeArgs),
    /// The clients paired with a folder's runtime: list, revoke
    Clients(commands::serve::ClientsArgs),
}

fn main() {
    // {{px}}'s names on the wire and the compute layer's prefix: first, before anything else
    {{px}}_runtime::init();
    let cli = Cli::parse();
    let level = if cli.verbose { tracing::Level::DEBUG } else { tracing::Level::WARN };
    tracing_subscriber::fmt().with_max_level(level).with_writer(std::io::stderr).init();

    let result = match cli.command {
        Command::Doctor => commands::doctor::run(),
{%- if gpu %}
        Command::Run(args) => commands::run::run(args, cli.runtime.as_deref()),
        Command::Serve(args) => commands::serve::run(args, cli.runtime.as_deref()),
{%- else %}
        Command::Run(args) => commands::run::run(args),
        Command::Serve(args) => commands::serve::run(args),
{%- endif %}
        Command::Pipeline(args) => commands::pipeline::run(args),
        Command::Session(args) => commands::session::run(args),
        Command::Clients(args) => commands::serve::clients(args),
    };
    let status = match result {
        Ok(()) => 0,
        Err(e) => {
            eprintln!("error: {e:#}");
            1
        }
    };
{%- if gpu %}
    // A program's last line: skips the GPU driver's teardown at exit (kitchen-compute `exit_now`)
    {{px}}_core::compute::exit_now(status);
{%- else %}
    std::process::exit(status);
{%- endif %}
}
