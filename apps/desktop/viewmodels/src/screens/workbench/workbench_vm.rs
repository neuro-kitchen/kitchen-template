//! The workbench's state: the open session, a summary of what it holds, and the status line.
//! Plain Rust: the screen (`{{px}}_app_views::screens::workbench::WorkbenchScreen`) owns it and
//! redraws after each change.

use std::collections::BTreeMap;

use kitchen_client::{Caller, Source, Target};
use kitchen_contract::{Format, Pipeline};
use {{px}}_app_runtime::ProjectRuntime;
use {{px}}_session::{Command, Document, Session, SessionResult};

/// What the workbench shows about the open session.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Summary {
    /// The session's name.
    pub name: String,
    /// "2 sources · 3 pipeline nodes · 1 view"
    pub counts: String,
}

/// A run to submit: who asks, what runs, on which files.
pub struct RunRequest {
    pub caller: Caller,
    pub target: Target,
    pub filling: BTreeMap<String, Source>,
}

impl RunRequest {
    /// Submits it (blocking: call off the UI thread). Returns the run's id.
    pub fn submit(self, runtime: &ProjectRuntime) -> Result<String, String> {
        runtime.run(&self.caller, self.target, self.filling).map_err(|e| e.to_string())
    }
}

pub struct Workbench {
    session: Session,
    status: String,
}

impl Workbench {
    pub fn new(document: Document) -> Self {
        Self { session: Session::new(document), status: "Ready".into() }
    }

    pub fn document(&self) -> &Document {
        self.session.document()
    }

    /// The status line: "Ready", or why the last change was refused.
    pub fn status(&self) -> &str {
        &self.status
    }

    /// The session's pipeline (what the Pipeline workspace opens).
    pub fn pipeline(&self) -> &Pipeline {
        &self.session.document().pipeline
    }

    /// Replaces the pipeline (the Pipeline workspace's edits), recorded and undoable.
    pub fn set_pipeline(&mut self, pipeline: Pipeline) {
        if &pipeline != self.pipeline() {
            self.apply(Command::SetPipeline { pipeline });
        }
    }

    /// The run of the pipeline: its sources filled with the session's files, in order, or why it
    /// cannot run. Submitted with [`RunRequest::submit`] off the UI thread (a page's runtime answers
    /// only there), then [`Workbench::started`] with what it said.
    pub fn run_request(&self) -> Result<RunRequest, String> {
        let pipeline = self.pipeline().clone();
        if pipeline.outputs.is_empty() {
            return Err("nothing to run: the pipeline writes no output".into());
        }
        let files = &self.session.document().sources;
        if files.len() < pipeline.sources.len() {
            return Err(format!("the pipeline reads {} sources; the session has {}", pipeline.sources.len(), files.len()));
        }
        let format = Format::parse("raw-f32").map_err(|e| e.to_string())?;
        let filling: BTreeMap<String, Source> = pipeline
            .sources
            .iter()
            .zip(files)
            .map(|((name, ty), file)| {
                (name.clone(), Source::Path { path: file.into(), ty: ty.clone(), format: format.clone() })
            })
            .collect();
        Ok(RunRequest { caller: Caller::new("person", "{{px}}-app"), target: Target::Pipeline { pipeline }, filling })
    }

    /// What the runtime said to a run: its id, or why it did not start.
    /// Says `status` on the status line (a source that did not open).
    pub fn tell(&mut self, status: impl Into<String>) {
        self.status = status.into();
    }

    pub fn started(&mut self, result: &Result<String, String>) {
        self.status = match result {
            Ok(run) => format!("run {run} started"),
            Err(why) => format!("the run did not start: {why}"),
        };
    }

    pub fn summary(&self) -> Summary {
        let d = self.session.document();
        let n = |count: usize, one: &str, many: &str| format!("{count} {}", if count == 1 { one } else { many });
        Summary {
            name: d.name.clone(),
            counts: [n(d.sources.len(), "source", "sources"), n(d.pipeline.nodes.len(), "pipeline node", "pipeline nodes"), n(d.views.len(), "view", "views")].join(" · "),
        }
    }

    /// Applies a change (recorded, undoable); a refused change is said in the status.
    pub fn apply(&mut self, command: Command) {
        let result = self.session.apply(command);
        self.after(result);
    }

    pub fn undo(&mut self) {
        let result = self.session.undo();
        self.after(result);
    }

    fn after(&mut self, result: SessionResult<()>) {
        self.status = match result {
            Ok(()) => "Ready".into(),
            Err(e) => e.to_string(),
        };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_new_session_reads_ready_with_nothing_in_it() {
        let w = Workbench::new(Document::new("untitled"));
        assert_eq!(w.status(), "Ready");
        assert_eq!(w.summary(), Summary { name: "untitled".into(), counts: "0 sources · 0 pipeline nodes · 0 views".into() });
    }

    #[test]
    fn undo_with_nothing_to_undo_is_said_in_the_status() {
        let mut w = Workbench::new(Document::new("untitled"));
        w.undo();
        assert_ne!(w.status(), "Ready", "the refusal is shown");
    }
}
