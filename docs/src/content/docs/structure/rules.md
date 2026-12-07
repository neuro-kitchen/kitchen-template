---
title: Rules
description: "{{px}}.toml, what cargo xtask checks, and the conventions every neuro-kitchen project keeps."
sidebar:
  order: 8
---

`{{px}}.toml` states the project:

| Table | Says |
|---|---|
| `[project]` | name, prefix, environment prefix (`{{PX}}_`), `gpu`, the field, the licence |
| `[build]` | the profile, crates left out of the build or the tests, features |
| `[layout]` | the packages and parts, in order |
| `[places.*]` | what each part may not use (`lib`: no kitchen runtime crates, no drawing; `domain`, `bindings`, `tools`: no drawing) |
| `[rules]` | exceptions (each with why and the step that drops it), the line limit |

`cargo xtask check-layers` fails when a crate is not placed, depends upward, uses what its place
forbids, or links code under another licence. `cargo xtask check-lines` fails on a file over 1000
lines. CI runs both on every pull request.

## Conventions

- **Upstream first.** A change every app needs goes into kitchen, and every app gets it with a
  version bump; the project keeps only its own code.
- **Raw data is never written.** An op is non-destructive; a run writes new files.
- **Readers keep the stored dtype and units.** Conversion belongs to the step that needs it.
- **Every tunable value is a setting with a visible default.**
- **One concept per module, files under 1000 lines.** Kernels one per file in `kernels/`;
  optimized variants in their own files behind a selector.
{%- if gpu %}
- **Runtimes are chosen at run time** (`{{PX}}_RUNTIME`), and every kernel is tested on every
  compiled-in runtime against the host.
- **Programs end with `kitchen_compute::exit_now`.** Libraries never call it.
{%- endif %}

The rules for speed, threads, reading, GPUs, drawing and the browser that every app on kitchen
follows are in kitchen's guide:
[Performance and data rules](https://neuro-kitchen.github.io/kitchen/learn/performance-and-data/).
