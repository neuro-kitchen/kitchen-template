use cubecl::prelude::*;
use {{px}}_benchmarks::gb_per_s;
use {{px}}_model::compute::bench::time_device;
use {{px}}_model::compute::{ComputeTarget, ComputeTask};
use {{px}}_ops::scale::{Scale, execute_scale};

struct Bench;

impl ComputeTask for Bench {
    type Output = ();

    fn run(self, client: Client) {
        for len in [1 << 20, 1 << 24, 1 << 27] {
            let input = client.empty(len * size_of::<f32>());
            let output = client.empty(len * size_of::<f32>());
            let time =
                time_device(&client, 20, || execute_scale::<f32>(&client, &input, &output, len, Scale::default()));
            // Read once and written once
            let rate = gb_per_s(2 * len * size_of::<f32>(), time.as_secs_f64());
            println!(
                "{:<6} scale {len:>10} values: {:>8.3} ms, {rate:>6.1} GB/s",
                client.name(),
                time.as_secs_f64() * 1e3
            );
        }
    }
}

#[test]
#[ignore = "timing: run with --ignored on an idle machine"]
fn bench_scale() {
    {{px}}_model::init();
    for target in ComputeTarget::for_tests() {
        target.run(Bench).unwrap();
    }
}
