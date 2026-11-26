//! The {{px}} engine in a browser worker: what `{{px}} serve` is to a page served by a server, this
{%- if gpu %}
//! is to a page that runs alone (GitHub Pages). It runs in a dedicated web worker, so it can own the
//! browser's WebGPU device (a device belongs to the thread that made it) while the page draws.
{%- else %}
//! is to a page that runs alone (GitHub Pages). It runs in a dedicated web worker, so the page keeps
//! drawing while it computes.
{%- endif %}
//!
//! The page sends the same requests it sends a server (`{{px}}-stream`) and gets the same answers,
//! so the app's web build (`{{px}}-app-web`) does not know which one it talks to.
#![cfg(target_family = "wasm")]

use wasm_bindgen::prelude::*;
{%- if gpu %}

/// Start-up: the compute layer's prefix, then the browser's GPU (asynchronous in a browser).
#[wasm_bindgen]
pub async fn start() -> Result<(), JsValue> {
    {{px}}_model::init();
    {{px}}_model::compute::open_browser_gpu().await.map_err(|e| JsValue::from_str(&e))
}

/// Why the browser took its GPU back, once it has (a reload opens a new one).
#[wasm_bindgen]
pub fn gpu_lost() -> Option<String> {
    {{px}}_model::compute::browser_gpu_lost()
}
{%- else %}
/// Start-up (asynchronous, as a worker's start-up may need to be later).
#[wasm_bindgen]
pub async fn start() -> Result<(), JsValue> {
    {{px}}_model::init();
    Ok(())
}
{%- endif %}

/// The node ids of a pipeline spec (JSON) in the order they run, or why it cannot run.
#[wasm_bindgen]
pub fn pipeline_order(spec: &str) -> Result<Vec<String>, JsValue> {
    let spec: {{px}}_pipeline::PipelineSpec =
        serde_json::from_str(spec).map_err(|e| JsValue::from_str(&e.to_string()))?;
    let order = spec.order().map_err(|e| JsValue::from_str(&e.to_string()))?;
    Ok(order.into_iter().map(|n| n.id.clone()).collect())
}
