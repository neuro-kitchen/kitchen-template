# {{project-name}}
{%- if gpu %}

{{description}}: written once in [CubeCL](https://github.com/tracel-ai/cubecl) and run on any GPU
(wgpu: Vulkan, Metal, DirectX 12; CUDA; ROCm / HIP) or the CPU, with the device chosen at run time.
{%- else %}

{{description}}.
{%- endif %}
One runtime behind a Rust library, a Python package, a command line, a desktop app, a page in the
browser and a server, on [kitchen](https://github.com/neuro-kitchen/kitchen)'s shared runtime.

```bash
pip install {{px}}            # Python
cargo add {{px}}              # Rust
{%- if gpu %}
{{px}} doctor                 # which runtimes and devices this machine has
{%- else %}
{{px}} doctor                 # what this build can do: its operations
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

The neuro-kitchen app tree; each folder is explained in the docs (`docs/`, Structure).

| Folder | What |
|---|---|
| `packages/hub/` | `{{px}}-hub`: the artifacts it downloads (kitchen-downloads) |
| `packages/{{px}}/lib/` | the library: `{{px}}-core` (types, errors{% if gpu %}, compute{% endif %}), `{{px}}-ops` (one folder per op family{% if gpu %}, kernels in `kernels/`{% endif %}), `{{px}}` (the library for users) |
| `packages/{{px}}/domain/` | its data on kitchen's runtime: `{{px}}-data` (the `Domain`), `{{px}}-formats`, `{{px}}-pipeline` (its ops as `Operation`s), `{{px}}-session` |
| `packages/{{domain}}/` | the field: `lib/{{px}}-{{domain}}` |
| `packages/runtime/` | `{{px}}-runtime`: the names on the wire, the `Runner`, the local runtime and the server |
| `packages/python/` | the Python package (`bindings/`: the crates) |
| `apps/desktop/` | the app, MVVM: `runtime` → `viewmodels` → `api` → `views` → `app` / `web` (and `engine-web`); `plugins/{{domain}}` |
| `apps/cli/` | the `{{px}}` command |
| `tools/` | separate programs the app runs (other licences) |
| `benchmarks/`, `docs/`, `deploy/`, `xtask/` | timings, the site (Astro), the server container, `cargo xtask` |

How the parts depend on each other, and the rules that keep them that way:
[ARCHITECTURE.md](ARCHITECTURE.md) and the docs. How to build and test: [CONTRIBUTING.md](CONTRIBUTING.md).

## Licence

MIT OR Apache-2.0, at your option. Upstream code under another licence keeps it, and is never
linked into the others: it runs as a program from `tools/` (see [ARCHITECTURE.md](ARCHITECTURE.md#licences)).
