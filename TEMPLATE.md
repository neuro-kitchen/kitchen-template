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
git add -A && git commit -m "chore: project from kitchen-template 0.2.0"
```

## With or without a GPU

The `gpu` question decides how the project computes. Everything else (layers, contracts, front
ends, CI) is the same.

| | `gpu = true` (dsp-kitchen, lucem) | `gpu = false` (garnish, kitchen-orchestrate) |
|---|---|---|
| `<px>-model` | re-exports `kitchen-compute`; `Shape::device_len` checks the 32-bit limit | types and errors only |
| `<px>-ops` | CubeCL kernels with their launchers, tested on every runtime | host functions over slices, tested against a reference |
| `cargo xtask new-op` | launcher, kernel, per-runtime test | operation and test |
| pipeline, CLI, Python | device buffers; `--runtime`, `{{PX}}_RUNTIME`, `.runtime` | host values; no runtime choice |
| benchmarks, image | kernel timings; NVIDIA and Mesa image stages | none; a plain image |

`kitchen.toml` records the answer (`gpu`), and the copied-as-is workflows and xtask read it from
there.

## What you get

- **Layers** (ARCHITECTURE.md): model → library → engine → domain → facade → serve →
  viewmodels → views → plugins → frontends. `domain/` holds the project's own part; `app/` is MVVM
  (view-models with no drawing, views drawing them). They're stated in `kitchen.toml` and checked by
  `cargo xtask check-layers` in CI.
- **One build:** a single profile and feature set, used through `cargo xtask build | test`.
- **Contracts:** the pipeline spec and the session document carry a `SCHEMA_VERSION`, migrations
  with fixture tests, and committed JSON Schemas that a test keeps current.
- **A worked operation** (`scale`) in the layout `cargo xtask new-op <name>` writes: launcher,
  kernel beside it, and a runtime test against a host reference.
- **Front ends over one session document:** CLI, MCP tools for agents, the desktop app (view-models and views
  without a domain, the domain as a plugin), the app in a browser, and Python bindings (one
  extension, stubs generated).
- **CI and release:** checks, tests on the CPU runtime, wheels, and resumable trusted
  publishing to crates.io and PyPI. All copied as-is: they read `kitchen.toml`, not project
  names.

## Depends on kitchen

Infrastructure comes from `neuro-kitchen/kitchen` as published crates: `kitchen-compute`,
`kitchen-ui` and `kitchen-shell`.

**`kitchen-compute` isn't published yet.** It's on kitchen's `feat/compute` branch, written but
not built (its README has the steps for adopting it in dsp-kitchen and lucem). Until it's on
crates.io, a generated project builds against a kitchen checkout through a `[patch.crates-io]` in
a parent `.cargo/config.toml` (CONTRIBUTING.md).

Also in kitchen:
- `kitchen-net` (a server's certificate authority, pairing with a short code, TLS for QUIC) is on
  branch `feat/network`, written but not built.
- `kitchen-hub` (verified downloads) is on `main`, not yet on crates.io.

Still planned: `kitchen-table`. `<px> serve` isn't in the template yet; it comes with the first
server built on kitchen-net.

## Status

**Written, never compiled.** The session that wrote it had no build or test step. What was
checked:
- both variants (`gpu` yes and no) are rendered and checked;
- with a GPU, the rendering equals the 0.1.0 template's, byte for byte, apart from the intended
  changes;
- every manifest of a rendered project parses (`cargo metadata`);
- every Rust file parses and is formatted (`rustfmt`);
- every placeholder is a known one;
- the layer rules hold on the rendered workspace.

Expect small API fixes on the first build, most likely in the GPUI app code (`gpui-kit` moves
weekly) and the `rmcp` macros. The patterns are copied from dsp-kitchen 0.0.13 and lucem 0.0.6,
which compile.

## Changing the template

- Keep `xtask/` and `.github/workflows/` generic: they're copied without placeholders
  (cargo-generate.toml `exclude`).
- In templated files, `{{` only ever opens a placeholder. A Rust format string with escaped
  braces, or a shell `${{…}}`, breaks generation.
- Bump `version` in `kitchen.toml` [template] when projects should notice a change, and note it in
  a CHANGELOG entry.
- `{% if gpu %}` blocks: render and check both variants before committing. Tags that strip
  whitespace (`{%-`) also swallow a blank line before them: put the blank line after the tag
  instead, and use `{%- if gpu -%}` when a whole file starts with the condition.
