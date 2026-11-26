{%- if gpu -%}
# Benchmarks

Never published. `kernels/` times the operations on each runtime, device-synchronised
(`kitchen_compute::bench::time_device`); results are committed under `*/results/*.json` so a change
in speed shows in review.

```bash
cargo xtask test -- --ignored --nocapture bench_          # every runtime compiled in and usable
{{PX}}_TEST_RUNTIMES=cuda cargo xtask test -- --ignored --nocapture bench_scale
```

Run in a fresh process on an idle machine; the first call of each kernel compiles it, so timings
start after a warm-up.
{%- else -%}
# Benchmarks

Never published. Timings of the operations on representative data, run in a fresh process on an
idle machine; results are committed under `*/results/*.json` so a change in speed shows in review.
{%- endif %}
