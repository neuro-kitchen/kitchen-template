---
title: MVVM
description: "apps/desktop: the runtime, the view-models, the plugin API, the views, and the entry points."
sidebar:
  order: 4
---

The app is Model–View–ViewModel. Each crate depends only on the ones before it:

```
runtime  →  viewmodels  →  api  →  views  →  app | web
                                ↑
                         plugins/{{domain}}
```

| Crate | Holds | Never |
|---|---|---|
| `runtime` (`{{px}}-app-runtime`) | where the project's runtime is (`project_runtime`: in-process, or a paired server); `platform/`: what differs between the desktop and a page, one file each (`desktop`, `desktop_remote`, `web`, `web_remote`) | draws |
| `viewmodels` (`{{px}}-app-viewmodels`) | each screen's state and commands as plain Rust, `screens/<s>/<s>_vm.rs`; every change to the document is a `{{px}}_session::Command`; the `AppPlugin` trait | draws; uses gpui |
| `api` (`{{px}}-app-api`) | what a plugin may use: `AppPlugin`, `PanelPlugin`, `register`, command ids, shared UI pieces (`ui/`) | holds app state |
| `views` (`{{px}}-app-views`) | drawing only: `app/` (the frame, `setup.rs`: workspaces, commands, keys) and `screens/<s>/{mod, <s>_screen, components/}`; kitchen's Pipeline workspace with {{px}}'s host | reaches the session or the runtime except through a view-model |
| `app`, `web` | entry points: init, register plugins, open the window | logic |
| `plugins/<field>` | a field in the app: its formats, its panel | depends on anything but `api` |

## Why

- A view-model is tested without a window, and the command line and an agent drive the same
  commands a person does.
- Plugins see only `api`, so the views and view-models change without breaking them.
- kitchen-shell gives the frame (title bar, workspaces, menus, commands, keys, the Jobs list) and
  kitchen-pipeline the Pipeline workspace; the app gives them its views and its `PipelineHost`.

## Adding a screen

1. Its view-model: `viewmodels/src/screens/<s>/{mod.rs, <s>_vm.rs}`, with tests.
2. Its view: `views/src/screens/<s>/{mod.rs, <s>_screen.rs, components/}`.
3. Its workspace and commands: `views/src/app/setup.rs` (`WorkspaceSpec::new`, `CommandSpec::new`);
   a command a plugin may call gets an id in `api/src/commands.rs`.
