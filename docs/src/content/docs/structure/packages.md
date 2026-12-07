---
title: Packages
description: "packages/: one folder per package, parts lowest first, a crate per concern."
sidebar:
  order: 2
---

A package is a group of crates that ship together: `packages/<package>/<part>/<crate>`. Parts are
ordered, lowest first, and a crate depends only on parts at or below its own:

| Part | Holds | May use |
|---|---|---|
| `lib` | compute only, usable from a notebook with no app | kitchen's published compute crates only |
| a family part (e.g. `sorters`) | upstream code under its own licence | its upstream; run from `tools/` |
| `domain` | what kitchen's runtime walks: data, ops described to the contract, formats, documents | kitchen's runtime crates; no drawing |
| `bindings` | other languages (Python) | no drawing |

The packages, in `{{px}}.toml` `[layout]` order:

| Package | Crates |
|---|---|
| `hub` | `lib/{{px}}-hub`: the catalog of downloadable artifacts (weights, reference data), each with its SHA-256; downloads and checks are kitchen-downloads' |
| `{{px}}` | `lib/{{px}}-core`: the base types, shape, errors, `init()` and, with a GPU, `{{px}}_core::compute` (kitchen-compute). **No domain concepts.** |
| | `lib/{{px}}-ops`: the operations ([Operations](../ops/)) |
| | `lib/{{px}}`: the library for users: `{{px}}::core`, `{{px}}::ops` |
| | `domain/{{px}}-data`: `Recording`, kitchen-engine's `Domain`: how a source is cut into pieces, read, trimmed and written |
| | `domain/{{px}}-formats`: readers and writers |
| | `domain/{{px}}-pipeline`: each op as an `Operation` with its `OpSpec`; `catalog()`, `engine()` |
| | `domain/{{px}}-session`: the session document, its commands and undo, migrations |
| `{{domain}}` | `lib/{{px}}-{{domain}}`: the field's algorithms, on the core's ops. Its ops for the pipeline go in `domain/{{px}}-<name>` when the first one comes |
| `runtime` | `domain/{{px}}-runtime`: the binding to kitchen's runtime ([Binding to kitchen](../binding/)) |
| `python` | `bindings/{{px}}-py` (the one extension), `{{px}}-py-core`, `{{px}}-py-{{domain}}`; `python/` the package, `tests/` |

## Adding a package or a crate

- A new field: `packages/<field>/lib/{{px}}-<field>`, added to `[layout] packages` after `{{px}}`,
  and its plugin in `apps/desktop/plugins/<field>`.
- A new crate: in the part its dependencies allow, and in the workspace's `members` and
  `[workspace.dependencies]`. `cargo xtask check-layers` says where it may not go.
- Upstream code under another licence: a family part, `packages/<package>/<family>/<upstream>`,
  listed in `[project.licenses]` and `[rules]`, and run as a program from `tools/`.
