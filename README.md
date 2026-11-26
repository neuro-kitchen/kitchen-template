# {{project-name}}
{%- if gpu %}

{{description}}: written once in [CubeCL](https://github.com/tracel-ai/cubecl) and run on any GPU
(wgpu: Vulkan, Metal, DirectX 12; CUDA; ROCm / HIP) or the CPU, with the device chosen at run time.
{%- else %}

{{description}}.
{%- endif %}
One engine behind a Rust library, a Python package, a command line, a desktop app, a browser viewer
and tools for agents (MCP).

```bash
pip install {{px}}            # Python
cargo add {{px}}              # Rust
{%- if gpu %}
{{px}} doctor                 # which runtimes and devices this machine has
{%- else %}
{{px}} doctor                 # what this build can do: formats, operations
{%- endif %}
```

```python
import {{px}}
{%- if gpu %}
print({{px}}.runtime.available())
{%- else %}
print({{px}}.ops.scale([1.0, 2.0], factor=2.0))
{%- endif %}
```

## Layout

| Folder | What |
|---|---|
| `domain/` | **the project's own part (the model)**: `{{px}}-model` (types, errors{% if gpu %}, compute{% endif %}), `{{px}}-ops` ({% if gpu %}kernels{% else %}operations{% endif %}), `{{px}}-formats` (readers and writers), `{{px}}-{{domain}}` (the domain), `{{px}}` (the library for users) |
| `engine/` | the pipeline engine, the session document, the engine in a browser worker (moving to kitchen's shared runtime) |
| `third_party/` | upstream code under its own licence, one crate per upstream |
| `hub/`, `serve/` | downloads; network sessions and views |
| `app/` | the app, MVVM: `{{px}}-viewmodels` (each screen's state and commands, no drawing), `{{px}}-views` (drawing only), the desktop and browser builds; the command line and MCP tools |
| `plugins/` | the domain inside the app; separate programs the CLI runs |
| `bindings/python/` | the Python package |
| `playground/`, `benchmarks/`, `docs/`, `deploy/` | examples, timings, the site, the server container |

How the parts depend on each other, and the rules that keep them that way:
[ARCHITECTURE.md](ARCHITECTURE.md). How to build and test: [CONTRIBUTING.md](CONTRIBUTING.md).

## Licence

MIT OR Apache-2.0, at your option. Crates under `third_party/` keep their upstream's licence and are
never linked into the others (see [ARCHITECTURE.md](ARCHITECTURE.md#licences)).
