//! A pipeline run by kitchen's engine over a file, piece by piece: the output is the op applied to
//! the whole input, whatever the piece size.

use kitchen_contract::{Node, ParamValue, Pipeline, Type};
use kitchen_engine::Cancel;
use {{px}}_data::Recording;
use {{px}}_formats::Formats;

#[test]
fn a_pipeline_runs_piece_by_piece() {
    let dir = std::env::temp_dir().join(format!("{{px}}-pipeline-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let x: Vec<f32> = (0..1000).map(|i| i as f32).collect();
    std::fs::write(dir.join("x.f32"), x.iter().flat_map(|v| v.to_le_bytes()).collect::<Vec<u8>>()).unwrap();
    std::fs::write(dir.join("x.f32.json"), r#"{"dims":[1000]}"#).unwrap();

    let mut pipeline = Pipeline::new("{{px}}");
    pipeline.sources.insert("raw".into(), Type::new("signal"));
    pipeline.nodes.insert("gain".into(), Node::new("{{px}}:scale").with("factor", ParamValue::Number(2.0)));
    pipeline.connect("raw".parse().unwrap(), "gain.signal".parse().unwrap());
    pipeline.outputs.insert("out".into(), "gain.signal".parse().unwrap());

    let source = Formats::builtin().open(&dir.join("x.f32"), None).unwrap();
    let mut recording = Recording::new(source, 128, &dir.join("out")).unwrap();
{%- if gpu %}
    {{px}}_core::init();
    let Some(target) = {{px}}_core::compute::ComputeTarget::for_tests().into_iter().next() else { return };
    let engine = {{px}}_pipeline::engine(&recording, target);
{%- else %}
    let engine = {{px}}_pipeline::engine(&recording);
{%- endif %}
    let report = engine.run(&pipeline, &mut recording, &Cancel::new(), &mut |_| {}).unwrap();
    assert_eq!(report.pieces, 8);

    let bytes = std::fs::read(dir.join("out").join("out.f32")).unwrap();
    let y: Vec<f32> = bytes.chunks_exact(4).map(|b| f32::from_le_bytes(b.try_into().unwrap())).collect();
    assert_eq!(y, x.iter().map(|v| v * 2.0).collect::<Vec<_>>());
}
