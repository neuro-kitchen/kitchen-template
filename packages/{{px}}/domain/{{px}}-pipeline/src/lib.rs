//! {{px}}'s operations as the neuro-kitchen contract describes them, and the engine that runs a
//! pipeline of them over {{px}}'s data (docs: Binding to kitchen, steps 2 and 3).
//!
//! - [`catalog`]: every op's description ([`OpSpec`]: ports, parameters, margin), what the Pipeline
//!   workspace draws, what a pipeline is checked against, what an agent reads.
//! - [`engine`]: kitchen-engine's [`Engine`] for a [`Recording`], with every op added.
//! - [`ops`]: one [`Operation`](kitchen_engine::Operation) per op: the description, and the call
//!   into `{{px}}-ops` that does the work for one piece.
//!
//! An op's work is `{{px}}-ops`' (on the device or the host); this crate only says what the op is
//! and moves values in and out. The field's ops (`{{px}}-{{domain}}`) are added the same way.

pub mod ops;

use kitchen_contract::{Catalog, OpSpec};
use kitchen_engine::Engine;
{%- if gpu %}
use {{px}}_core::compute::ComputeTarget;
{%- endif %}
use {{px}}_data::Recording;

/// Every op's description, by id.
pub fn specs() -> Vec<OpSpec> {
    vec![ops::scale_spec()]
}

/// {{px}}'s catalog: the types its data carries and every op.
pub fn catalog() -> Catalog {
    let mut catalog = Catalog::new({{px}}_data::port_types());
    for spec in specs() {
        catalog.add(spec).expect("{{px}}'s op descriptions check");
    }
    catalog
}

/// The engine for `recording`, with every op added{% if gpu %}, running on `target`'s device{% endif %}.
{%- if gpu %}
pub fn engine(recording: &Recording, target: ComputeTarget) -> Engine<Recording> {
    let mut engine = Engine::new(recording);
    engine.add(ops::Scale::new(target)).expect("{{px}}'s op descriptions check");
    engine
}
{%- else %}
pub fn engine(recording: &Recording) -> Engine<Recording> {
    let mut engine = Engine::new(recording);
    engine.add(ops::Scale::new()).expect("{{px}}'s op descriptions check");
    engine
}
{%- endif %}

#[cfg(test)]
mod tests {
    #[test]
    fn the_catalog_checks() {
        let catalog = super::catalog();
        assert!(catalog.get("{{px}}:scale").is_some());
    }
}
