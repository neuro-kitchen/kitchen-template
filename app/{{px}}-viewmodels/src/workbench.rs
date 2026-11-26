//! The workbench's state: the open session, a summary of what it holds, and the status line.
//! Plain Rust: the view (`{{px}}_views::WorkbenchView`) owns it and redraws after each change.

use {{px}}_session::{Command, Document, Session, SessionResult};

/// What the workbench shows about the open session.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Summary {
    /// The session's name.
    pub name: String,
    /// "2 sources · 3 pipeline nodes · 1 view"
    pub counts: String,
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
