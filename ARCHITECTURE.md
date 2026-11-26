# Architecture

Every neuro-kitchen project has the same shape. This shape comes from what dsp-kitchen and lucem
learned building the same kind of tool twice. This file explains the shape. `kitchen.toml` states
it as data, and `cargo xtask check-layers` checks it on every pull request.

## Two tiers

| Tier | Where | What |
|---|---|---|
| Shared infrastructure | [`neuro-kitchen/kitchen`](https://github.com/neuro-kitchen/kitchen), one release tag | `kitchen-ui` + `kitchen-shell` (the app's widgets and frame), `kitchen-hub` (verified downloads), `kitchen-compute` (runtime choice, device lifetime, launch geometry, autotune), `kitchen-net` (a server's certificate authority, pairing, TLS for QUIC), `kitchen-pipeline` (steps, graphs, scripts checked and confirmed); planned: `kitchen-table` (Polars) |
| The project | this repository | `domain/`: the data type, its kernels and formats, the domain; `engine/`: the pipeline and session document (moving to kitchen's shared runtime); `app/`: the screens as view-models and views |

A fix to infrastructure is made once, in kitchen, and every project picks it up with a version
bump. A project never copies infrastructure code in. If it needs something kitchen lacks, add it
to kitchen.

## Layers

Lowest first. A crate depends only on crates in its own layer or below.

```
tools          xtask, {{px}}-benchmarks
frontends      {{px}}-cli  {{px}}-app  {{px}}-app-web  {{px}}-py (+ {{px}}-py-core, {{px}}-py-{{domain}})
plugins        {{px}}-app-{{domain}}
views          {{px}}-views
viewmodels     {{px}}-viewmodels  {{px}}-mcp  {{px}}-engine-web
serve          {{px}}-stream
facade         {{px}}
domain         {{px}}-{{domain}}
engine         {{px}}-pipeline  {{px}}-session  {{px}}-view
library        {{px}}-ops  {{px}}-formats  {{px}}-hub
model          {{px}}-model{% if gpu %}   (→ kitchen-compute){% endif %}
```

### What each layer owns

- **model**: the project's base data type, its shape and units, and its error type.
{%- if gpu %} It re-exports
  `kitchen-compute` as `{{px}}_model::compute` and provides `init()`.
{%- else %} It provides
  `init()`.
{%- endif %} **No domain concepts here.**
  In dsp-kitchen, recordings, time and channel masks grew into `dspk-core`. They belong in the
  domain crate, or in `{{px}}-formats` if they're a format concern.
{%- if gpu %}
- **library**: kernels (`{{px}}-ops`), formats (`{{px}}-formats`) and the catalog of downloadable
  artifacts (`{{px}}-hub`). Algorithm code takes a CubeCL `Client` and never inspects the device.
{%- else %}
- **library**: operations (`{{px}}-ops`), formats (`{{px}}-formats`) and the catalog of downloadable
  artifacts (`{{px}}-hub`).
{%- endif %}
- **engine**: the pipeline (a graph of ops as data, run on any target), the **session document**
  (what the app, the CLI and an agent all read and edit), and views (pyramids or envelopes for
  display).
- **domain**: what makes this project more than generic processing. It's built on the layers
  below, and front ends reach it through plugins and registration points. Front ends never reach
  into it directly.
- **facade**: `{{px}}` re-exports the library for users (`{{px}}::ops::…`).
- **serve**: network sessions. Who may connect (authority, pairing, TLS) is `kitchen-net`'s; the
  project's messages live
  here.
- **viewmodels**: the app is MVVM. `{{px}}-viewmodels` holds each screen's state and commands as
  plain Rust, with no drawing, so it is tested without a window; it is the app **without a
  domain**. It defines `AppPlugin` (formats, operations), and the domain arrives as a plugin
  (`plugins/app/{{px}}-app-{{domain}}`). dsp-kitchen works this way; lucem's app-core depended on
  its domain crate directly, which is what this rule prevents. `{{px}}-mcp` holds the agents' tools
  over the session document.
- **views**: `{{px}}-views` draws the view-models with kitchen-ui and kitchen-shell, and nothing
  else: a view never reaches the session or the pipeline itself, only its view-model. Plugins draw
  their panels through its `PanelPlugin`. The desktop and browser builds share it.
- **frontends**: programs and extension modules. Each one calls `{{px}}_model::init()` first,
  registers its plugins, and holds no logic of its own beyond argument parsing and presentation.

### Folders are not layers

Folders group crates by what they are: `serve/` holds both the stream and the view crate, and
`third_party/` holds every upstream crate. Layers are what may depend on what. `kitchen.toml`
holds both mappings.

## Rules (checked)

`cargo xtask check-layers` fails on any of these:

1. **Every crate is placed.** A new crate goes into a layer in `kitchen.toml`, or under
   `[rules] isolated`.
2. **No upward dependencies.** Dev-dependencies are exempt, so a test may drive the pipeline.
3. **No forbidden dependencies.** Polars only comes in through `kitchen-table`, so the whole
   workspace has one feature set and one version.
4. **Isolated licences.** A crate under another licence (`third_party/`) may only be a dependency
   of the crates listed for it, which are separate programs that front ends run and never link.
   Every other crate carries the project licence.

`deny.toml` adds:
- no crate with a known vulnerability
- only allowed licences
- crates.io as the only source
- one `gpui-kit` and one `wgpu` in the build

## Contracts

Three documents outlive the code that writes them: **the session document**, **the pipeline
spec** and **the wire protocol**. Old files must keep opening. Each of them has:

- a `SCHEMA_VERSION` constant, written into every file;
- a `migrate.rs` that brings any older version up to the current one, one step at a time, with a
  test per step on a fixture of the old version;
- a JSON Schema generated from the types (`schemars`) and committed under `docs/public/schemas/`.
  A test fails when the committed schema is stale, so a change to the format is always visible in
  review.

## Conventions

These are the lessons both projects learned:
{%- if gpu %}

- **One build.** Everything uses `--profile validate` with the default features (wgpu + CUDA +
  CPU). Build and test only through `cargo xtask build` / `cargo xtask test`. Narrow tests by name
  (`cargo xtask test -- <module>::`), never with `-p`: a package subset resolves features
  differently and rebuilds CubeCL and wgpu.
- **Runtimes are chosen at run time, not at build time.** Use `{{PX}}_RUNTIME` and
  `{{PX}}_TEST_RUNTIMES`.
- **Every kernel is tested on every compiled-in runtime** against a host reference.
  `cargo xtask new-op <name>` lays out an operation that way: a launcher, a kernel beside it, and
  a runtime test.
- **One concept per module.** Kernels live in a `kernels.rs` (or `kernels/`) beside the code that
  launches them.
{%- else %}
- **One build.** Everything uses `--profile validate`. Build and test only through
  `cargo xtask build` / `cargo xtask test`. Narrow tests by name (`cargo xtask test -- <module>::`),
  never with `-p`: a package subset resolves features differently and rebuilds.
- **Every operation is tested against a reference:** a direct computation, or SciPy's /
  statsmodels' results kept as fixtures. `cargo xtask new-op <name>` lays out an operation and its
  test.
- **One concept per module.**
{%- endif %}
- **Every tunable value is a setting with a visible default:** a config field, or a Python keyword
  with its default in the signature. Never a constant buried in a function.
{%- if gpu %}
- **Kernels use 32-bit indices.** Sizes are checked where they're chosen
  (`kitchen_compute::device_elements`).
- **Programs end with `kitchen_compute::exit_now`** once their results are written, which skips
  the GPU driver's teardown races. Libraries never call it.
{%- endif %}
- **Commit messages:** `type(scope): summary` (`feat`, `fix`, `perf`, `docs`, `test`, `ci`,
  `refactor`, `chore`). The body says what changed and how it was checked.

## Licences

The project is MIT OR Apache-2.0. Upstream code ported into the project lives in
`third_party/<upstream>` under that upstream's licence:

- One crate per upstream project, even if that means a copy.
- The module docs and the crate's `NOTICE.md` name the source (file, version).
- A GPL crate is reached only through a separate program in `plugins/cli/`. The front ends run it
  as a process and never link it. `cargo tree -i <crate>` must show only that program, and
  `check-layers` enforces this.
