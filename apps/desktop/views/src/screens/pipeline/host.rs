//! {{px}}'s host for kitchen's Pipeline workspace: the catalog is `{{px}}-pipeline`'s, an edit
//! becomes a session command, a run goes to the project's runtime through the workbench.

use std::sync::Arc;

use gpui_kit::{App, WeakEntity, Window};
use kitchen_contract::{Catalog, Pipeline};
use kitchen_pipeline::{PipelineDoc, PipelineHost};

use crate::screens::workbench::WorkbenchScreen;

pub struct PxHost {
    workbench: WeakEntity<WorkbenchScreen>,
    catalog: Arc<Catalog>,
}

impl PxHost {
    pub fn new(workbench: WeakEntity<WorkbenchScreen>) -> Self {
        Self { workbench, catalog: Arc::new({{px}}_pipeline::catalog()) }
    }
}

impl PipelineHost for PxHost {
    fn catalog(&self, _cx: &App) -> Arc<Catalog> {
        self.catalog.clone()
    }

    /// The workbench runs it (the same run as the Run command); the canvas says what happened.
    fn run(&self, pipeline: Pipeline, doc: WeakEntity<PipelineDoc>, _window: &mut Window, cx: &mut App) {
        let ran = self.workbench.update(cx, |w, cx| {
            w.set_pipeline(pipeline, cx);
            let doc = doc.clone();
            w.run(move |said, cx| { let _ = doc.update(cx, |d, cx| d.set_status(said, cx)); }, cx);
        });
        if ran.is_err() {
            let _ = doc.update(cx, |d, cx| d.set_status("the workbench is closed", cx));
        }
    }

    /// An edit on the canvas: the session follows, as one command (undoable with the rest).
    fn changed(&self, pipeline: &Pipeline, cx: &mut App) {
        let pipeline = pipeline.clone();
        let _ = self.workbench.update(cx, |w, cx| w.set_pipeline(pipeline, cx));
    }
}
