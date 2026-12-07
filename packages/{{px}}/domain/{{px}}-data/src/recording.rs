//! [`Recording`]: a file opened by `{{px}}-formats`, walked in windows, each output written to a
//! new file of the run's folder.

use std::collections::BTreeMap;
use std::fs::File;
use std::io::{BufWriter, Write as _};
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use kitchen_engine::{Context, Domain, EngineError, Graph, Piece, PortType, Result, domain::windows};
use {{px}}_core::Shape;
use {{px}}_formats::Source;

use crate::Value;

/// One source, read in windows of `piece_len` values (along the flat order of its shape), and the
/// files its outputs go to (`<out_dir>/<output>.f32`, with `<output>.f32.json` for the shape:
/// the format `{{px}}-formats` reads back).
pub struct Recording {
    source: Mutex<Box<dyn Source>>,
    shape: Shape,
    piece_len: usize,
    out_dir: PathBuf,
    outputs: BTreeMap<String, BufWriter<File>>,
}

impl Recording {
    /// `source`, walked in windows of `piece_len` values, writing into `out_dir` (made if missing).
    pub fn new(source: Box<dyn Source>, piece_len: usize, out_dir: &Path) -> Result<Self> {
        std::fs::create_dir_all(out_dir).map_err(|e| EngineError::Io(format!("{}: {e}", out_dir.display())))?;
        let shape = source.shape().clone();
        Ok(Self { source: Mutex::new(source), shape, piece_len, out_dir: out_dir.to_path_buf(), outputs: BTreeMap::new() })
    }

    /// The file an output is written to.
    pub fn output_path(&self, name: &str) -> PathBuf {
        self.out_dir.join(format!("{name}.f32"))
    }
}

impl Domain for Recording {
    type Data = Value;

    fn name(&self) -> &str {
        "{{px}}"
    }

    fn port_types(&self) -> Vec<PortType> {
        crate::port_types()
    }

    fn pieces(&self, _graph: &Graph, margin: Context) -> Result<Vec<Piece>> {
        Ok(windows(self.shape.len(), self.piece_len, margin))
    }

    fn read(&self, _name: &str, _ty: &PortType, piece: &Piece) -> Result<Value> {
        let mut source = self.source.lock().unwrap_or_else(|e| e.into_inner());
        let values = source.read(piece.read.start[2], piece.read.size[2]).map_err(|e| EngineError::Io(e.to_string()))?;
        Ok(Value::Signal(values))
    }

    fn trim(&self, data: Value, _ty: &PortType, piece: &Piece) -> Result<Value> {
        let inner = piece.inner()[2].clone();
        Ok(Value::Signal(data.into_signal()[inner].to_vec()))
    }

    fn write(&mut self, name: &str, _ty: &PortType, _piece: &Piece, data: Value) -> Result<()> {
        let path = self.output_path(name);
        let file = match self.outputs.entry(name.to_string()) {
            std::collections::btree_map::Entry::Occupied(o) => o.into_mut(),
            std::collections::btree_map::Entry::Vacant(v) => {
                let file = File::create(&path).map_err(|e| EngineError::Io(format!("{}: {e}", path.display())))?;
                v.insert(BufWriter::new(file))
            }
        };
        let bytes: Vec<u8> = data.into_signal().iter().flat_map(|v| v.to_le_bytes()).collect();
        file.write_all(&bytes).map_err(|e| EngineError::Io(format!("{}: {e}", path.display())))
    }

    fn finish(&mut self) -> Result<()> {
        let shape = serde_json::to_string(&self.shape).map_err(|e| EngineError::Io(e.to_string()))?;
        for (name, file) in &mut self.outputs {
            file.flush().map_err(|e| EngineError::Io(format!("{name}: {e}")))?;
            let sidecar = self.out_dir.join(format!("{name}.f32.json"));
            std::fs::write(&sidecar, &shape).map_err(|e| EngineError::Io(format!("{}: {e}", sidecar.display())))?;
        }
        Ok(())
    }
}
