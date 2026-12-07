//! `{{px}} pipeline`: the operations, a pipeline's check, the format's JSON Schema.

use std::path::PathBuf;

use clap::Args;
use kitchen_contract::Pipeline;

#[derive(Args, Debug)]
pub struct PipelineArgs {
    /// The pipeline to check (.json)
    path: Option<PathBuf>,
    /// Print the operations (their ports and parameters, JSON) instead
    #[arg(long, conflicts_with_all = ["path", "schema"])]
    ops: bool,
    /// Print the pipeline format's JSON Schema instead
    #[arg(long, conflicts_with = "path")]
    schema: bool,
}

pub fn run(args: PipelineArgs) -> anyhow::Result<()> {
    if args.schema {
        println!("{}", serde_json::to_string_pretty(&schemars::schema_for!(Pipeline))?);
        return Ok(());
    }
    let catalog = {{px}}_pipeline::catalog();
    if args.ops {
        println!("{}", serde_json::to_string_pretty(&catalog.all().collect::<Vec<_>>())?);
        return Ok(());
    }
    let path = args.path.ok_or_else(|| anyhow::anyhow!("a pipeline to check, --ops or --schema"))?;
    let pipeline = super::read_pipeline(&path)?;
    match pipeline.check(&catalog) {
        Ok(plan) => println!("{}: {} nodes, in order: {}", path.display(), plan.order.len(), plan.order.join(" → ")),
        Err(problems) => {
            for p in &problems {
                eprintln!("{p}");
            }
            anyhow::bail!("{}: {} problems", path.display(), problems.len());
        }
    }
    Ok(())
}
