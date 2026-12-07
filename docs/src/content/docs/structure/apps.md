---
title: Apps and targets
description: "The desktop app, a page (served or alone), the command line and a server: one runtime behind each."
sidebar:
  order: 6
---

| Target | Entry point | The runtime it calls |
|---|---|---|
| Desktop | `apps/desktop/app` (`{{px}}-app`) | the session folder's `Local`, in-process; or a paired server |
| A page a server served | `apps/desktop/web` (`{{px}}-app-web`), from `{{px}} serve --web dist` | the server's, over WebTransport (Connect where UDP is blocked) |
| A page alone (GitHub Pages) | the same page | its engine worker (`{{px}}-engine-web`): the catalog and checks; runs need a server |
| Command line | `apps/cli` (`{{px}}`) | the folder's `Local` |
| Server | `{{px}} serve` | its folder's `Local`, served |
| Python | `packages/python` | the library directly (`{{px}}.ops`, `{{px}}.pipeline`) |

What differs between the desktop and a page lives in one place,
`apps/desktop/runtime/src/platform/`: threads, files, paired servers, where compute runs.

## The command line

| Command | Does |
|---|---|
| `{{px}} doctor` | the version, the operations{% if gpu %}, each compute runtime and whether it works here{% endif %} |
| `{{px}} run pipeline.json -i raw=data.f32` | a pipeline on files of a folder; results kept in `.{{px}}/` |
| `{{px}} pipeline [file] [--ops] [--schema]` | checks a pipeline, lists the ops, prints the format's schema |
| `{{px}} session new/show/apply` | creates, prints, changes a session document |
| `{{px}} serve [--bind] [--web] [--pair]` | serves a folder's runtime |
| `{{px}} clients [revoke NAME]` | the clients paired with a folder's runtime |

Each command is a module in `apps/cli/src/commands/`, with its own arguments; `main.rs` only
parses and dispatches.

## Building the page

```bash
apps/desktop/web/build.sh        # the app (threaded) and the engine, into apps/desktop/web/dist
{{px}} serve --web apps/desktop/web/dist
```

It needs the pinned nightly (gpui's web platform), wasm-bindgen-cli at the version in
`Cargo.lock`, wasm-opt, brotli and jq.
