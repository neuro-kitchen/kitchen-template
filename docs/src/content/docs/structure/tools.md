---
title: Tools and benchmarks
description: "tools/ for separate programs, benchmarks/ for timings, xtask/ for the build."
sidebar:
  order: 7
---

| Folder | Holds |
|---|---|
| `tools/<kind>-<name>` | separate programs the app or the command line runs as a process: code under another licence (a GPL sorter), or a program with heavy dependencies of its own. Never linked: `{{px}}.toml` `[rules]` keeps it that way |
| `benchmarks/` | timings{% if gpu %}: `benchmarks/kernels` times each kernel on each runtime{% endif %}; results kept with the machine they ran on |
| `xtask/` | `cargo xtask`: the one build (`build`, `test`, `clippy`), the checks (`check-layers`, `check-lines`) and `new-op`. Generic: it reads `{{px}}.toml` through the root `Cargo.toml` (`[workspace.metadata.kitchen] layout`) |

Build and test only through `cargo xtask build` and `cargo xtask test`: one profile (`validate`)
and one feature set. Narrow tests by name (`cargo xtask test -- scale::`), never with `-p`.
