# Contributing to {{px}}

Thanks for helping. Issues are welcome for bugs, for results that differ from their reference, and
for features (the forms ask for what we need to reproduce). For a security problem, see
[SECURITY.md](SECURITY.md) instead.

## Setup

```bash
git clone https://github.com/neuro-kitchen/{{project-name}} && cd {{project-name}}
uv sync                                   # Python development environment
{%- if gpu %}
cargo xtask build                         # every crate, wgpu + CUDA + CPU runtimes, --profile validate
{%- else %}
cargo xtask build                         # every crate, --profile validate
{%- endif %}
cd packages/python && uv run --project ../.. maturin develop --profile validate && cd ../..
```
{%- if gpu %}

CUDA and HIP are loaded at run time, so you don't need a toolkit to build. The CPU runtime
downloads a prebuilt LLVM on its first build.
{%- endif %}

## One build

`cargo xtask build` and `cargo xtask test` (short forms: `cargo vb`, `cargo vt`) always use the
same profile and features. Any other combination recompiles
{%- if gpu %} CubeCL and wgpu
{%- else %} the dependencies
{%- endif %} from scratch. So:

- **Narrow tests by name:** `cargo xtask test -- view:: budget::`. Never use `-p`, which takes
  other features and rebuilds.
{%- if gpu %}
- **Pick runtimes at run time:** `{{PX}}_TEST_RUNTIMES=cuda` (or `wgpu`, `cpu`).
- **Timings:** run `cargo xtask test -- --ignored --nocapture bench_` in a fresh process. See
  [benchmarks](benchmarks/README.md).
{%- endif %}

## Tests
{%- if gpu %}

- Every kernel is tested on every runtime compiled in, against a host reference. CI has no GPU and
  runs only the CPU runtime, so run the GPU runtimes locally when you change a kernel.
- If a kernel has several implementations (vector widths, tiles), it's autotuned. Test each choice
  against the scalar one.
- A new operation: `cargo xtask new-op <name>` writes the launcher, the kernel and its runtime
  test, and registers them.
{%- else %}

- Every operation is tested against a reference: a direct computation, or SciPy's / statsmodels'
  results kept as fixtures.
- A new operation: `cargo xtask new-op <name>` writes the operation and its test, and registers
  them.
{%- endif %}

## Code

- Follow [ARCHITECTURE.md](ARCHITECTURE.md): layers, contracts, conventions.
  `cargo xtask check-layers` must pass.
- Match the surrounding code: naming, comment density, module layout.
- Commit messages: `type(scope): summary`. The body says what changed and how it was checked.

## Working on kitchen at the same time

The kitchen crates come from kitchen's `versions/v0.0.16` branch (then its tag){% if gpu %}, and
`kitchen-compute` from crates.io{% endif %}. To use a local kitchen checkout, put a `.cargo/config.toml` in the
folder that holds both checkouts. Cargo reads it from parent folders, so this repository's own
committed config stays untouched. Patch every kitchen crate the project uses, or two copies end up
in the build:

```toml
[patch."https://github.com/neuro-kitchen/kitchen"]
kitchen-contract = { path = "kitchen/data/kitchen-contract" }
kitchen-engine = { path = "kitchen/runtime/kitchen-engine" }
kitchen-client = { path = "kitchen/runtime/kitchen-client" }
kitchen-server = { path = "kitchen/runtime/kitchen-server" }
kitchen-network = { path = "kitchen/runtime/kitchen-network" }
kitchen-web = { path = "kitchen/runtime/kitchen-web" }
kitchen-downloads = { path = "kitchen/runtime/kitchen-downloads" }
kitchen-ui = { path = "kitchen/interface/kitchen-ui" }
kitchen-shell = { path = "kitchen/interface/kitchen-shell" }
kitchen-pipeline = { path = "kitchen/interface/kitchen-pipeline" }
```

## Licences

{{px}} is MIT OR Apache-2.0. Code ported from another project lives in its package's `<family>/<upstream>` part
under its upstream's licence (see [ARCHITECTURE.md](ARCHITECTURE.md#licences)). By contributing, you agree
that your contribution is licensed the same way as the code it changes.
