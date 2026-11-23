//! `{{px}}`: a thin command line over the library. Each command lives in its own module with its
//! own arguments (`commands/`); this file only parses, dispatches, and ends the process.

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
    /// What this build can do: version, formats, operations
{%- endif %}
    Doctor,
    /// Run a pipeline spec (.toml or .json) over a file
    Run(commands::run::RunArgs),
    /// Check a pipeline spec, or print its JSON Schema
    Spec(commands::spec::SpecArgs),
    /// Create, show or change a session document
    Session(commands::session::SessionArgs),
    /// Serve the agents' tools (Model Context Protocol) over stdin/stdout
    Mcp,
}

fn main() {
    {{px}}::init();
    let cli = Cli::parse();
    let level = if cli.verbose { tracing::Level::DEBUG } else { tracing::Level::WARN };
    tracing_subscriber::fmt().with_max_level(level).with_writer(std::io::stderr).init();

    let result = match cli.command {
        Command::Doctor => commands::doctor::run(),
{%- if gpu %}
        Command::Run(args) => commands::run::run(args, cli.runtime.as_deref()),
{%- else %}
        Command::Run(args) => commands::run::run(args),
{%- endif %}
        Command::Spec(args) => commands::spec::run(args),
        Command::Session(args) => commands::session::run(args),
        Command::Mcp => commands::mcp(),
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
    {{px}}::core::compute::exit_now(status);
{%- else %}
    std::process::exit(status);
{%- endif %}
}
