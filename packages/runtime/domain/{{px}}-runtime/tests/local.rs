//! The in-process runtime: one op run on a file of the folder, kept with its run record, its
//! output the op applied to the whole input.

use std::collections::BTreeMap;

use kitchen_client::{Caller, Runtime, Source, Target};
use kitchen_contract::{Format, ParamValue, RunStatus, Type};

#[test]
fn an_op_runs_and_is_kept() {
    let dir = std::env::temp_dir().join(format!("{{px}}-runtime-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let x: Vec<f32> = (0..300).map(|i| i as f32).collect();
    std::fs::write(dir.join("x.f32"), x.iter().flat_map(|v| v.to_le_bytes()).collect::<Vec<u8>>()).unwrap();
    std::fs::write(dir.join("x.f32.json"), r#"{"dims":[300]}"#).unwrap();

    {{px}}_runtime::init();
{%- if gpu %}
    let Some(target) = {{px}}_core::compute::ComputeTarget::for_tests().into_iter().next() else { return };
    let rt = {{px}}_runtime::local(&dir, target, 1).unwrap();
{%- else %}
    let rt = {{px}}_runtime::local(&dir, 1).unwrap();
{%- endif %}
    let me = Caller::new("test", "{{px}}");
    let target = Target::Op {
        op: "{{px}}:scale".into(),
        params: [("factor".to_string(), ParamValue::Number(3.0))].into(),
    };
    let source = Source::Path { path: dir.join("x.f32"), ty: Type::new("signal"), format: Format::parse("raw-f32").unwrap() };
    let run = rt.run(&me, target, BTreeMap::from([("signal".to_string(), source)])).unwrap();
    let record = rt.wait(&me, &run).unwrap();
    assert_eq!(record.status, RunStatus::Succeeded, "{record:?}");
    assert!(record.outputs.contains_key("signal"));
}
