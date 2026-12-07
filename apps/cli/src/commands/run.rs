//! `{{px}} run`: a pipeline on files of a folder, on the folder's runtime (kitchen-client's
//! `Local`): the same run the app and a server make, kept in `<folder>/.{{px}}/` with its record.

use std::collections::BTreeMap;
use std::path::PathBuf;

use clap::Args;
use kitchen_client::{Caller, Runtime as _, Source, Target};
use kitchen_contract::{Format, RunStatus};

#[derive(Args, Debug)]
pub struct RunArgs {
    /// The pipeline (.json)
    pipeline: PathBuf,
    /// Each source of the pipeline: `name=file` (a file the folder holds)
    #[arg(short, long = "input", value_name = "NAME=FILE", required = true)]
    inputs: Vec<String>,
    /// The folder: its runtime, and its store (`.{{px}}/`) the results are kept in
    #[arg(long, default_value = ".")]
    folder: PathBuf,
}

{%- if gpu %}
pub fn run(args: RunArgs, runtime: Option<&str>) -> anyhow::Result<()> {
    let target = super::target(runtime)?;
    let rt = {{px}}_runtime::local(&args.folder, target, 1)?;
{%- else %}
pub fn run(args: RunArgs) -> anyhow::Result<()> {
    let rt = {{px}}_runtime::local(&args.folder, 1)?;
{%- endif %}
    let pipeline = super::read_pipeline(&args.pipeline)?;
    let format = Format::parse("raw-f32").map_err(anyhow::Error::msg)?;
    let mut filling = BTreeMap::new();
    for input in &args.inputs {
        let (name, file) = input.split_once('=').ok_or_else(|| anyhow::anyhow!("--input {input}: name=file"))?;
        let ty = pipeline.sources.get(name).ok_or_else(|| anyhow::anyhow!("the pipeline has no source '{name}'"))?;
        filling.insert(name.to_string(), Source::Path { path: file.into(), ty: ty.clone(), format: format.clone() });
    }
    let me = Caller::new(std::env::var("USER").unwrap_or_else(|_| "someone".into()), "{{px}}-cli");
    let run = rt.run(&me, Target::Pipeline { pipeline }, filling)?;
    let record = rt.wait(&me, &run)?;
    match &record.status {
        RunStatus::Succeeded => {
            for (name, id) in &record.outputs {
                println!("{name}: {id}");
            }
            println!("run {run}: kept in {}", args.folder.join(".{{px}}").display());
            Ok(())
        }
        RunStatus::Failed { why } => anyhow::bail!("run {run} failed: {why}"),
        RunStatus::Cancelled => anyhow::bail!("run {run} was cancelled"),
    }
}
