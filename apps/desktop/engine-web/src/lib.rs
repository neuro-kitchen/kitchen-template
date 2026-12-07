//! The {{px}} engine in a browser worker (docs: Targets → a page alone): what `{{px}} serve` is
//! to a page a server served, this is to a page that runs alone (GitHub Pages). The page sends the
//! same encoded requests (`kitchen.runtime.v1`) and gets the same answers, so `{{px}}-app-web` does
//! not know which one it talks to.
//!
//! - [`PageRuntime`]: the runtime the worker answers with (plain Rust, tested natively): the
//!   catalog, its types, and pipeline checks. A page alone keeps no results: runs are answered as
//!   unsupported until the project gives them a place (the browser's storage).
//! - `Engine` (WebAssembly): what kitchen-web's `engine-worker.js` holds (`build.sh` copies it
//!   from kitchen-web); `answer(bytes)` is `kitchen_web::worker::answer` over [`PageRuntime`].

use kitchen_client::{Answer, Caller, Reply, Request, Runtime, RuntimeError};
use kitchen_contract::{CONTRACT_VERSION, Catalog, Margin, TypeDescription};

/// {{px}}'s runtime in a page.
pub struct PageRuntime {
    catalog: Catalog,
}

impl Default for PageRuntime {
    fn default() -> Self {
        Self { catalog: {{px}}_pipeline::catalog() }
    }
}

impl Runtime for PageRuntime {
    fn call(&self, _caller: &Caller, request: Request) -> Reply<Answer> {
        match request {
            Request::Hello { .. } => Ok(Answer::Welcome {
                contract: CONTRACT_VERSION.into(),
                capabilities: vec![],
                apps: vec!["{{px}}".into()],
            }),
            Request::Types => Ok(Answer::Types {
                types: self
                    .catalog
                    .types()
                    .iter()
                    .map(|t| TypeDescription {
                        name: t.clone(),
                        summary: "{{px}}'s type".into(),
                        formats: vec![],
                        axes: vec![],
                    })
                    .collect(),
            }),
            Request::Ops { .. } => Ok(Answer::Ops { ops: self.catalog.all().cloned().collect() }),
            Request::PipelineCheck { pipeline } => Ok(match pipeline.check(&self.catalog) {
                Ok(plan) => Answer::Checked { order: plan.order, margin: plan.margin, problems: vec![] },
                Err(problems) => Answer::Checked {
                    order: vec![],
                    margin: Margin::NONE,
                    problems: problems.iter().map(|p| p.to_string()).collect(),
                },
            }),
            other => Err(RuntimeError::Unsupported(format!("a page alone does not answer {other:?}: it keeps no results"))),
        }
    }
}

#[cfg(target_family = "wasm")]
mod worker {
    use wasm_bindgen::prelude::*;

    /// The engine, as kitchen-web's `engine-worker.js` holds it: one encoded request in, one encoded answer out.
    #[wasm_bindgen]
    pub struct Engine {
        runtime: super::PageRuntime,
    }

    #[wasm_bindgen]
    impl Engine {
        #[wasm_bindgen(constructor)]
        pub fn new() -> Engine {
            {{px}}_core::init();
            Engine { runtime: super::PageRuntime::default() }
        }
{%- if gpu %}

        /// Opens the browser's GPU (asynchronous in a browser); the worker awaits it once. Resolves
        /// to why the engine cannot compute on the GPU, "" when it can (kitchen-web's protocol).
        pub fn ready(&self) -> js_sys::Promise {
            wasm_bindgen_futures::future_to_promise(async {
                let why = {{px}}_core::compute::open_browser_gpu().await.err().unwrap_or_default();
                Ok(JsValue::from_str(&why))
            })
        }
{%- endif %}

        /// The answer to one encoded request.
        pub fn answer(&self, request: Vec<u8>) -> Vec<u8> {
            kitchen_web::worker::answer(&self.runtime, &request)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_page_alone_lists_the_ops_and_refuses_runs() {
        let rt = PageRuntime::default();
        let me = Caller::new("you", "page");
        let Answer::Ops { ops } = rt.call(&me, Request::Ops { filter: Default::default() }).unwrap() else { panic!() };
        assert!(ops.iter().any(|o| o.id == "{{px}}:scale"));
        assert!(matches!(
            rt.call(&me, Request::RunCancel { run: "r".into() }),
            Err(RuntimeError::Unsupported(_))
        ));
    }
}
