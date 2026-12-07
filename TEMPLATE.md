# kitchen-template

The starting point of every new neuro-kitchen project. It's the shape dsp-kitchen and lucem
arrived at, written down once and checked. This file is about the template itself; it isn't
copied into generated projects. `README.md` and everything else are, with the placeholders
filled in.

## Use

```bash
cargo install cargo-generate
cargo generate --git https://github.com/neuro-kitchen/kitchen-template --name my-project
```

cargo-generate asks for:

| Placeholder | Example | Used for |
|---|---|---|
| `px` | `dspk` | crate names (`dspk-core`), the Python package, the CLI binary |
| `PX` | `DSPK` | environment variables (`DSPK_RUNTIME`) |
| `domain` | `synapse` | the domain crate, its app plugin and Python submodule |
| `gpu` | yes / no | whether it computes on the GPU (CubeCL); see below |
| `description` | one line | manifests, README, docs, CLI `--help` |
| `copyright_holder`, `github_author`, `year` | | licences, manifests, CITATION.cff |

Then, in the new project:

```bash
UPDATE_SCHEMAS=1 cargo xtask test -- committed_schema_is_current   # writes docs/public/schemas/*.json
cargo xtask check-layers
cargo xtask build && cargo xtask test
git add -A && git commit -m "chore: project from kitchen-template 0.0.4"
```

## With or without a GPU

The `gpu` question decides how the project computes. Everything else (layers, contracts, front
ends, CI) is the same.

| | `gpu = true` (dsp-kitchen, lucem) | `gpu = false` (garnish, kitchen-orchestrate) |
|---|---|---|
| `<px>-core` | re-exports `kitchen-compute`; `Shape::device_len` checks the 32-bit limit | types and errors only |
| `<px>-ops` | CubeCL kernels with their launchers, tested on every runtime | host functions over slices, tested against a reference |
| `cargo xtask new-op` | launcher, kernel, per-runtime test | operation and test |
| pipeline, CLI, Python | device buffers; `--runtime`, `{{PX}}_RUNTIME`, `.runtime` | host values; no runtime choice |
| benchmarks, image | kernel timings; NVIDIA and Mesa image stages | none; a plain image |

`<px>.toml` records the answer (`gpu`), and the copied-as-is workflows and xtask read it from
there.

## What you get

- **The app tree** (docs: Structure): `packages/<package>/<part>/<crate>` with parts `lib` →
  `domain` → `bindings`, `apps/desktop/` as MVVM (`runtime → viewmodels → api → views → app/web`,
  plugins on `api` only), `apps/cli/`, `tools/`. Stated in `<px>.toml` (`[layout]`, `[places]`,
  `[rules]`) and checked by `cargo xtask check-layers` in CI.
- **On kitchen's runtime** (docs: Binding to kitchen): `<px>-data` is kitchen-engine's `Domain`,
  `<px>-pipeline` the ops as `Operation`s with their `OpSpec`s, `<px>-runtime` the `Runner`, the
  local runtime (`.<px>/` store) and the server (kitchen-server, paired clients). The app's
  Pipeline workspace, frame and commands are kitchen's.
- **One build:** a single profile and feature set, used through `cargo xtask build | test`.
- **Contracts:** pipelines are kitchen's format; the session document carries a `SCHEMA_VERSION`,
  migrations with fixture tests, and a committed JSON Schema that a test keeps current.
- **A worked operation** (`scale`) in the family layout `cargo xtask new-op <family> [name]`
  writes: `mod.rs`, `host.rs` (the reference) and, with a GPU, `device.rs` and `kernels/<name>.rs`.
- **Front ends over one runtime:** CLI, the desktop app, the app in a browser (served, or alone
  with its engine worker), a server, and Python bindings (one extension, stubs generated). Agents
  use kitchen's tools (kitchen-chat) over the same commands.
- **CI and release:** checks, tests on the CPU runtime, wheels, and resumable trusted
  publishing to crates.io and PyPI. All copied as-is: they read `<px>.toml`, not project names.
- **Docs:** an Astro Starlight site (`docs/`, built with Bun), one page per folder of the tree.

## Depends on kitchen

Infrastructure comes from [`neuro-kitchen/kitchen`](https://github.com/neuro-kitchen/kitchen)
v0.0.16 (`branch = "versions/v0.0.16"` until it is tagged, then `tag = "v0.0.16"`): contract,
engine, client, server, network, web, downloads, threads, ui, shell and pipeline; `kitchen-compute`
from crates.io with a GPU. Every kitchen crate comes from the same version. To work on kitchen at
the same time, see CONTRIBUTING.md.

## Status

**Built and tested.** CI (`.github/workflows/template.yml`) generates a project with and without a
GPU on every pull request and checks that no placeholder is left, the layers, cargo-deny, and
tests (without a GPU) or every target's build (with one). The GPU kernels' own tests need a GPU
and run where there is one.

## Changing the template

- Keep `xtask/` and `.github/workflows/` generic: they're copied without placeholders
  (cargo-generate.toml `exclude`).
- In templated files, `{{` only ever opens a placeholder. A Rust format string with escaped
  braces, or a shell `${{…}}`, breaks generation.
- Bump `version` in `{{px}}.toml` [template] when projects should notice a change, and note it in
  a CHANGELOG entry.
- Versions follow kitchen's: `0.0.x`, and the release is tagged `v0.0.x`. History: 0.0.1, the
  first template; 0.0.2, the `gpu` question; 0.0.3, `domain/` and the app as view-models and views; 0.0.4, the app tree
  (`packages/ apps/ tools/`) on kitchen v0.0.16's runtime, and the docs site.
- `{% if gpu %}` blocks: render and check both variants before committing. Tags that strip
  whitespace (`{%-`) also swallow a blank line before them: put the blank line after the tag
  instead, and use `{%- if gpu -%}` when a whole file starts with the condition.
