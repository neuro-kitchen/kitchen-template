//! `scale` against its host reference on every compiled-in runtime.

use cubecl::prelude::*;
use {{px}}_core::compute::{ComputeTarget, ComputeTask};
use {{px}}_ops::scale::{Scale, execute_scale};

use crate::common::{max_err, signal};

struct Check;

impl ComputeTask for Check {
    type Output = ();

    fn run(self, client: Client) {
        let x = signal(10_007);
        let params = Scale { factor: 0.5, offset: -3.0 };
        let input = client.create_from_slice(f32::as_bytes(&x));
        let output = client.empty(x.len() * size_of::<f32>());
        execute_scale::<f32>(&client, &input, &output, x.len(), params);
        let got = f32::from_bytes(&client.read_one_unchecked(output)).to_vec();
        let expected: Vec<f32> = x.iter().map(|v| v * 0.5 - 3.0).collect();
        assert!(max_err(&got, &expected) < 1e-4, "{}: scale", client.name());
    }
}

#[test]
fn matches_the_host_reference_on_every_runtime() {
    {{px}}_core::init();
    let targets = ComputeTarget::for_tests();
    assert!(!targets.is_empty(), "no runtime to test (compiled in, usable, and allowed by {{PX}}_TEST_RUNTIMES)");
    for target in targets {
        target.run(Check).unwrap();
    }
}
