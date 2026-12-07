# Architecture

Every neuro-kitchen project has the same shape: the shape dsp-kitchen and lucem arrived at,
standardized on kitchen v0.0.16. This file explains it briefly; the docs (`docs/`, Structure)
have a page per folder. `{{px}}.toml` states it as data (`[layout]`, `[places]`, `[rules]`), and
`cargo xtask check-layers` checks it on every pull request.

## Two tiers

| Tier | Where | What |
|---|---|---|
| Shared infrastructure | [`neuro-kitchen/kitchen`](https://github.com/neuro-kitchen/kitchen), one version | the contract (ops, types, pipelines), the engine (pieces, margins), the runtime (client, store, server, network, web), the app's frame and workspaces (ui, shell, pipeline){% if gpu %}, and `kitchen-compute` (runtime choice, device lifetime, launch geometry){% endif %} |
| The project | this repository | its data, its ops{% if gpu %} and kernels{% endif %}, its field, its runtime binding, its screens |

A fix to infrastructure is made once, in kitchen, and every project picks it up with a version
bump. A project never copies infrastructure code in. If it needs something kitchen lacks, add it
to kitchen.

## The tree

```
packages/<package>/<part>/<crate>     parts, lowest first: lib → (family) → domain → bindings
  hub/lib/{{px}}-hub                  the artifacts it downloads (kitchen-downloads)
  {{px}}/lib/{{px}}-core              types, errors{% if gpu %}, compute (kitchen-compute){% endif %}
  {{px}}/lib/{{px}}-ops               one folder per op family: mod, host{% if gpu %}, device, kernels/{% endif %}
  {{px}}/lib/{{px}}                   the library for users (core + ops)
  {{px}}/domain/{{px}}-data           the Domain kitchen's engine walks (pieces, read, write)
  {{px}}/domain/{{px}}-formats        readers and writers
  {{px}}/domain/{{px}}-pipeline       the ops as Operations, with their OpSpecs; the catalog
  {{px}}/domain/{{px}}-session        the session document
  {{domain}}/lib/{{px}}-{{domain}}    the field
  runtime/domain/{{px}}-runtime       names on the wire, the Runner, the local runtime, the server
  python/bindings/{{px}}-py*          the Python extension
apps/desktop/                         MVVM: runtime → viewmodels → api → views → app | web
  engine-web                          the runtime in a browser worker (a page alone)
  plugins/{{domain}}                  the field in the app, on api only
apps/cli/                             the {{px}} command (commands/)
tools/                                separate programs the app runs (other licences)
benchmarks/  xtask/  docs/  deploy/
```

### What each place owns

- **`lib`**: compute only, usable from a notebook with no app. Kitchen's published compute crates
  are the only kitchen crates allowed here.
{%- if gpu %} `{{px}}-core` re-exports `kitchen-compute` as `{{px}}_core::compute` and provides
  `init()`. Kernels take a CubeCL client and never inspect the device.
{%- else %} `{{px}}-core` provides `init()`.
{%- endif %} **No domain concepts in `-core`.**
- **`domain`**: what kitchen's runtime walks: the data (`{{px}}-data`, kitchen-engine's `Domain`),
  the ops described to the contract (`{{px}}-pipeline`), formats, the session document. No drawing.
- **the field** (`packages/{{domain}}/`): what makes the project more than generic processing, on
  the core and never the other way round. The app reaches it through a plugin.
- **`runtime`**: the binding to kitchen's runtime: `SERVICE` and `init()`, the `Runner` kitchen-
  client's `Local` runs jobs with, `local()` (results in `.{{px}}/`), `serve::bind()`.
- **`apps/desktop`**: MVVM. `runtime` (where the project's runtime is; desktop and page differences
  in `platform/`), `viewmodels` (each screen's state and commands, plain Rust, no drawing),
  `api` (what a plugin may use: the plugin traits, command ids, shared UI pieces), `views` (drawing
  only, in kitchen-shell's frame with kitchen's Pipeline workspace), `app` and `web` (entry points).
  Plugins depend on `api` only.
- **frontends** (`app`, `web`, `cli`, the Python extension): each calls `{{px}}_runtime::init()` (or
  `{{px}}_core::init()`) first, registers its plugins, and holds no logic beyond argument parsing
  and presentation.

## Rules (checked)

`cargo xtask check-layers` fails on any of these:

1. **Every crate is placed.** A crate lives at `packages/<package>/<part>/<crate>` with its
   package and part in `[layout]`, or under `apps/`, `tools/`, `benchmarks/`, `xtask/`.
2. **No upward dependencies.** Within a package, a part depends only on parts at or below it;
   `lib` never on `domain`. Dev-dependencies are exempt, so a test may drive the pipeline.
3. **Places forbid what they must not use** (`[places.*]`): no drawing below the apps, no kitchen
   runtime crates in `lib`.
4. **Isolated licences.** A crate under another licence may only be a dependency of the programs
   listed for it (`tools/`), which front ends run and never link.
5. **Files stay under 1000 lines** (`cargo xtask check-lines`).

Exceptions are listed in `[rules]`, each with why and the step that drops it.

`deny.toml` adds:
- no crate with a known vulnerability
- only allowed licences
- crates.io as the only source
- one `gpui-kit` and one `wgpu` in the build

## Contracts

Three documents outlive the code that writes them: **the session document**, **the pipeline**
and **the wire protocol**. Pipelines and the wire are kitchen's (`kitchen-contract`, versioned
there, schema from `{{px}} pipeline --schema`); the session document is this project's, and has:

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
  `cargo xtask new-op <family> [name]` lays out an operation that way.
- **One concept per module.** An op family is a folder: `host.rs` (the reference), `device.rs`
  (the launch), `kernels/<kernel>.rs` (one `#[cube]` function per file). An optimized variant goes
  in a new file beside the original, behind a selector.
{%- else %}
- **One build.** Everything uses `--profile validate`. Build and test only through
  `cargo xtask build` / `cargo xtask test`. Narrow tests by name (`cargo xtask test -- <module>::`),
  never with `-p`: a package subset resolves features differently and rebuilds.
- **Every operation is tested against a reference:** a direct computation, or SciPy's /
  statsmodels' results kept as fixtures. `cargo xtask new-op <family> [name]` lays out an
  operation and its test.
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

The project is MIT OR Apache-2.0. Upstream code ported into the project lives in a family part of
its package (`packages/<package>/<family>/<upstream>`) under that upstream's licence:

- One crate per upstream project, even if that means a copy.
- The module docs and the crate's `NOTICE.md` name the source (file, version).
- A GPL crate is reached only through a separate program in `tools/`. The front ends run it as a
  process and never link it. `cargo tree -i <crate>` must show only that program, and
  `check-layers` enforces this.
