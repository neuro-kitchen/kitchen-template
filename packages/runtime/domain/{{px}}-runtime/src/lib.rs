//! {{px}} on kitchen's runtime (docs: Binding to kitchen): what runs, where it is kept, and the
//! calls a view-model, a test, an agent and a server make, the same for every neuro-kitchen app.
//!
//! - [`SERVICE`] and [`init`]: {{px}}'s names on the wire. Every program calls [`init`] first.
//! - [`Px`]: kitchen-client's [`Runner`] for {{px}}: a pipeline (or one op) over a source, piece
//!   by piece, by `{{px}}-pipeline`'s engine over `{{px}}-data`'s [`Recording`]; its outputs written
//!   into the run's folder.
//! - [`local`]: the in-process runtime of a folder ([`Local`]): runs on compute workers, results kept
//!   by reference with a run record each in `<folder>/.{{px}}/` (kitchen-store), identical runs
//!   reused.
//! - [`serve`]: the same runtime served by kitchen-server (WebTransport; Connect, gRPC and gRPC-Web
//!   on TCP), clients paired with a short code.

#[cfg(not(target_family = "wasm"))]
pub mod serve;

use std::collections::BTreeMap;
use std::path::Path;
use std::sync::Arc;

use kitchen_client::{Cancel, Job, Local, Produced, Runner, RuntimeError, SourceEntry, Target};
use kitchen_contract::{Format, Node, ParamValue, Pipeline, Type};
{%- if gpu %}
use {{px}}_core::compute::ComputeTarget;
{%- endif %}
use {{px}}_data::{Recording, SIGNAL};
use {{px}}_formats::Formats;

/// The app's name in the store (`.{{px}}/`), in run records and on the wire.
pub const APP: &str = "{{px}}";

/// {{px}}'s names on the wire (kitchen-network uses them everywhere): the protocols, the pairing
/// identities, the WebTransport path (`/{{px}}`), `/{{px}}-serve.json`, the authority's name, the
/// page's token (`{{px}}-token`) and where paired servers are kept (`~/.config/{{px}}/servers/`).
/// Change them only with a new protocol version: existing pairings use them.
pub const SERVICE: kitchen_network::Service = kitchen_network::Service {
    name: APP,
    alpn: b"{{px}}-stream/1",
    pair_alpn: b"{{px}}-pair/1",
};

/// Puts {{px}}'s names in place, and the compute layer's prefix; every program calls it first.
pub fn init() {
    {{px}}_core::init();
    let ours = kitchen_network::set_service(SERVICE);
    debug_assert!(ours, "another project's service was set before {{px}}'s");
}

/// The values a piece holds (the engine reads this many at a time, with each op's margin).
pub const PIECE_LEN: usize = 1 << 20;

/// What runs {{px}}'s jobs for kitchen-client's [`Local`].
pub struct Px {
{%- if gpu %}
    target: ComputeTarget,
{%- endif %}
    piece_len: usize,
}

impl Px {
{%- if gpu %}
    /// Jobs on `target`'s device, `piece_len` values at a time.
    pub fn new(target: ComputeTarget, piece_len: usize) -> Self {
        Self { target, piece_len }
    }
{%- else %}
    /// Jobs `piece_len` values at a time.
    pub fn new(piece_len: usize) -> Self {
        Self { piece_len }
    }
{%- endif %}
}

impl Runner for Px {
    fn run(&self, job: &Job, cancel: &Cancel, progress: &mut dyn FnMut(usize, usize)) -> Result<Vec<Produced>, String> {
        let pipeline = match &job.target {
            Target::Pipeline { pipeline } => pipeline.clone(),
            Target::Op { op, params } => one_op(op, params)?,
        };
        // One source walked; a project with several reads each by its name in `Domain::read`
        let (_, path) = job.inputs.iter().next().ok_or("a run reads one source")?;
        let source = Formats::builtin().open(path, None).map_err(|e| e.to_string())?;
        let mut recording = Recording::new(source, self.piece_len, &job.out_dir).map_err(|e| e.to_string())?;
{%- if gpu %}
        let engine = {{px}}_pipeline::engine(&recording, self.target);
{%- else %}
        let engine = {{px}}_pipeline::engine(&recording);
{%- endif %}
        // The client's cancel, passed on to the engine between pieces
        let stop = kitchen_engine::Cancel::new();
        engine
            .run(&pipeline, &mut recording, &stop, &mut |p| {
                progress(p.done, p.pieces);
                if cancel.is_cancelled() {
                    stop.cancel();
                }
            })
            .map_err(|e| e.to_string())?;
        let format = Format::parse("raw-f32").expect("a format name");
        Ok(pipeline
            .outputs
            .keys()
            .map(|name| Produced {
                name: name.clone(),
                path: recording.output_path(name),
                ty: Type::new(SIGNAL),
                format: format.clone(),
            })
            .collect())
    }

    fn sources(&self, folder: &Path) -> Result<Vec<SourceEntry>, RuntimeError> {
        let mut found = Vec::new();
        let entries = std::fs::read_dir(folder).map_err(|e| RuntimeError::Io(format!("{}: {e}", folder.display())))?;
        for entry in entries.flatten() {
            let path = entry.path();
            if path.extension().is_some_and(|e| e == "f32") {
                found.push(SourceEntry {
                    path: entry.file_name().to_string_lossy().into_owned(),
                    ty: Type::new(SIGNAL),
                    format: Format::parse("raw-f32").expect("a format name"),
                });
            }
        }
        found.sort_by(|a, b| a.path.cmp(&b.path));
        Ok(found)
    }
}

/// One op as a pipeline: its inputs as sources, its outputs written, `params` on its node.
fn one_op(op: &str, params: &BTreeMap<String, ParamValue>) -> Result<Pipeline, String> {
    let catalog = {{px}}_pipeline::catalog();
    let spec = catalog.get(op).ok_or_else(|| format!("no op '{op}' in {{px}}"))?;
    let mut pipeline = Pipeline::new(APP);
    let mut node = Node::new(op);
    node.params = params.clone();
    pipeline.nodes.insert("op".into(), node);
    for port in &spec.inputs {
        pipeline.sources.insert(port.name.clone(), port.ty.clone());
        let to = format!("op.{}", port.name).parse().map_err(|e| format!("{e:?}"))?;
        pipeline.connect(port.name.parse().map_err(|e| format!("{e:?}"))?, to);
    }
    for port in &spec.outputs {
        pipeline.outputs.insert(port.name.clone(), format!("op.{}", port.name).parse().map_err(|e| format!("{e:?}"))?);
    }
    Ok(pipeline)
}

/// The in-process runtime of `folder`: {{px}}'s ops, runs on `workers` compute threads{% if gpu %} on
/// `target`'s device{% endif %}, the store in `<folder>/.{{px}}/`.
{%- if gpu %}
pub fn local(folder: &Path, target: ComputeTarget, workers: usize) -> Result<Local, RuntimeError> {
    Local::new(APP, {{px}}_pipeline::catalog(), folder, Arc::new(Px::new(target, PIECE_LEN)), workers)
}
{%- else %}
pub fn local(folder: &Path, workers: usize) -> Result<Local, RuntimeError> {
    Local::new(APP, {{px}}_pipeline::catalog(), folder, Arc::new(Px::new(PIECE_LEN)), workers)
}
{%- endif %}
