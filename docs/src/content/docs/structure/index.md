---
title: The tree
description: "Every folder of {{project-name}}, what it holds, and where to read more."
sidebar:
  order: 1
---

{{project-name}} follows the neuro-kitchen app tree, the same as dsp-kitchen's and lucem's. kitchen's docs
explain the standard ([App structure](https://neuro-kitchen.github.io/kitchen/apps/structure/)); these pages say where each part
is in this project. `{{px}}.toml` states the tree as data and `cargo xtask check-layers` checks
it on every pull request ([Rules](rules/)).

```
packages/                              crates, as packages/<package>/<part>/<crate>
  hub/lib/{{px}}-hub                   the artifacts it downloads
  {{px}}/lib/{{px}}-core               types, errors, compute
  {{px}}/lib/{{px}}-ops                operations, one folder per family
  {{px}}/lib/{{px}}                    the library for users
  {{px}}/domain/{{px}}-data            the Domain kitchen's engine walks
  {{px}}/domain/{{px}}-formats         readers and writers
  {{px}}/domain/{{px}}-pipeline        the ops described to kitchen, and the engine
  {{px}}/domain/{{px}}-session         the session document
  {{domain}}/lib/{{px}}-{{domain}}     the field
  runtime/domain/{{px}}-runtime        the binding to kitchen's runtime
  python/                              the Python package; bindings/ holds its crates
apps/
  desktop/                             the app, MVVM
    runtime viewmodels api views       the chain, lowest first
    app web engine-web                 desktop, page, page's engine worker
    plugins/{{domain}}                 the field in the app
  cli/                                 the {{px}} command
tools/                                 separate programs the app runs
benchmarks/ xtask/ docs/ deploy/       timings, cargo xtask, this site, the server container
```

| Read | For |
|---|---|
| [Packages](packages/) | `packages/`: parts, what each crate owns, what it may depend on |
| [Operations](ops/) | `{{px}}-ops`: the family layout, `kernels/`, adding an op |
| [MVVM](mvvm/) | `apps/desktop/`: runtime, view-models, api, views, plugins |
| [Binding to kitchen](binding/) | how {{px}} plugs into kitchen v0.0.16's runtime, step by step |
| [Apps and targets](apps/) | the desktop, a page (served or alone), the command line, a server |
| [Tools and benchmarks](tools/) | `tools/`, `benchmarks/`, `xtask/` |
| [Rules](rules/) | `{{px}}.toml`, the checks, the conventions |
