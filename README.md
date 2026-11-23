# {{project-name}}

{{description}}: written once in [CubeCL](https://github.com/tracel-ai/cubecl) and run on any GPU
(wgpu: Vulkan, Metal, DirectX 12; CUDA; ROCm / HIP) or the CPU, with the device chosen at run time.
One engine behind a Rust library, a Python package, a command line, a desktop app, a browser viewer
and tools for agents (MCP).

```bash
pip install {{px}}            # Python
cargo add {{px}}              # Rust
{{px}} doctor                 # which runtimes and devices this machine has
```

```python
import {{px}}
print({{px}}.runtime.available())
```

## Layout

| Folder | What |
|---|---|
| `crates/` | the library: `{{px}}-core` (types, errors, compute), `{{px}}-ops` (kernels), `{{px}}-io` (formats), `{{px}}` (all of them) |
| `engine/` | the pipeline engine, the session document, the engine in a browser worker |
| `{{domain}}/` | the domain |
| `third_party/` | upstream code under its own licence, one crate per upstream |
| `hub/`, `serve/` | downloads; network sessions and views |
| `app/` | the command line, MCP tools, the desktop app, the app in a browser |
| `plugins/` | the domain inside the app; separate programs the CLI runs |
| `bindings/python/` | the Python package |
| `playground/`, `benchmarks/`, `docs/`, `deploy/` | examples, timings, the site, the server container |

How the parts depend on each other, and the rules that keep them that way:
[ARCHITECTURE.md](ARCHITECTURE.md). How to build and test: [CONTRIBUTING.md](CONTRIBUTING.md).

## Licence

MIT OR Apache-2.0, at your option. Crates under `third_party/` keep their upstream's licence and are
never linked into the others (see [ARCHITECTURE.md](ARCHITECTURE.md#licences)).
