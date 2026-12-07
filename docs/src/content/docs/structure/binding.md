---
title: Binding to kitchen
description: "How {{px}} plugs into kitchen v0.0.16's runtime: names, data, ops, runner, store, server, page, app."
sidebar:
  order: 5
---

kitchen runs, keeps and serves; {{px}} says what its data is and what its ops do. Seven points
connect them, each in one place. kitchen's own docs explain the other side
([Binding an app](https://neuro-kitchen.github.io/kitchen/apps/binding/)).

| Step | kitchen | {{px}} | File |
|---|---|---|---|
| 1. Names on the wire | kitchen-network `Service` | `SERVICE`, `init()` | `packages/runtime/domain/{{px}}-runtime/src/lib.rs` |
| 2. Data | kitchen-engine `Domain` | `Recording` | `packages/{{px}}/domain/{{px}}-data/src/recording.rs` |
| 3. Ops | kitchen-contract `OpSpec`, kitchen-engine `Operation` | `Scale`, `catalog()`, `engine()` | `packages/{{px}}/domain/{{px}}-pipeline/src/` |
| 4. Runs | kitchen-client `Runner` | `Px` | `{{px}}-runtime/src/lib.rs` |
| 5. Store | kitchen-client `Local` | `local()` | `{{px}}-runtime/src/lib.rs` |
| 6. Server | kitchen-server `Server`, kitchen-network `Authority` | `serve::bind()` | `{{px}}-runtime/src/serve.rs` |
| 7. Page and app | kitchen-web `PageLink`, `worker::answer`; kitchen-shell, kitchen-pipeline | `{{px}}-engine-web`, `PxHost` | `apps/desktop/` |

## 1. Names on the wire

```rust
pub const SERVICE: kitchen_network::Service = kitchen_network::Service {
    name: "{{px}}",
    alpn: b"{{px}}-stream/1",
    pair_alpn: b"{{px}}-pair/1",
};

pub fn init() {
    {{px}}_core::init();
    kitchen_network::set_service(SERVICE);
}
```

The name becomes the WebTransport path (`/{{px}}`), `/{{px}}-serve.json`, the page's token and
`~/.config/{{px}}/servers/`. Every program calls `{{px}}_runtime::init()` first. Change the names
only with a new protocol version: pairings use them.

## 2. Data: the `Domain`

kitchen's engine runs a pipeline piece by piece; the `Domain` says how {{px}}'s data is cut, read
and written:

| Method | `Recording` does |
|---|---|
| `port_types()` | the types its ports carry (`signal`) |
| `pieces(graph, margin)` | windows along the samples (`domain::windows`), each with the margin the ops need |
| `read(source, piece)` | the piece's values from the source, margin included |
| `trim(value, piece)` | drops the margin (`piece.inner()`) |
| `write(output, piece, value)` | appends the piece to `<out>/<name>.f32` |
| `finish()` | flushes, writes each output's shape |

A project whose data is images uses `domain::tiles`; one whose data is tables cuts by rows.

## 3. Ops: `OpSpec` and `Operation`

Each op is described once and run by the engine:

```rust
pub fn scale_spec() -> OpSpec {
    OpSpec::new("{{px}}:scale", "Scale")
        .family("Basics")
        .input(PortSpec::new("signal", "signal"))
        .output(PortSpec::new("signal", "signal"))
        .param(ParamSpec::number("factor", 1.0))
        .param(ParamSpec::number("offset", 0.0))
}

impl Operation<Recording> for Scale {
    fn spec(&self) -> &OpSpec { &self.spec }
    fn run(&self, mut call: Call<'_, Recording>) -> Result<BTreeMap<String, Value>, String> {
        let params = scale::Scale { factor: call.number("factor")?, offset: call.number("offset")? };
        let x = call.take("signal")?.into_signal();
        // {{px}}-ops does the work, on the device or the host
        ...
    }
}
```

`catalog()` is what the Pipeline workspace draws, what a pipeline is checked against and what an
agent reads; `engine()` adds every op. An op that looks beyond its piece declares it
(`.context(Margin::time(before, after))`), and the engine reads that much more.

## 4. Runs: the `Runner`

`Px` implements kitchen-client's `Runner`: a job (one op, or a pipeline) over its inputs. It opens
the source, makes a `Recording`, runs the engine with the job's cancel and progress, and returns
what it wrote (`Produced`: name, path, type, format). `sources()` lists the files of a folder the
runtime offers.

## 5. Store: `local()`

```rust
Local::new("{{px}}", {{px}}_pipeline::catalog(), folder, Arc::new(Px::new(...)), workers)
```

The in-process runtime of a folder: runs on compute workers, results kept by reference in
`<folder>/.{{px}}/` with a run record each (inputs, parameters, who, when), and identical runs
reused. The app, `{{px}} run`, the tests and the server all use it. Raw data is never written: a run
writes new files.

## 6. Server: `serve::bind()`

The same `Local` behind kitchen-server: WebTransport, and Connect, gRPC and gRPC-Web on TCP. Its
certificate authority lives in `<folder>/.{{px}}/authority`; a client pairs once with a one-time
code (`{{px}} serve --pair`) and comes back with a certificate or a token. `{{px}} clients` lists
and revokes them. `--web apps/desktop/web/dist` serves the app's page from the same server.

## 7. Page and app

- **A page a server served** signs in (`kitchen_web::sign_in`) and gets a `PageLink`: the server's
  runtime, behind the same `Runtime` trait.
- **A page alone** starts its engine worker: kitchen-web's `engine-worker.js` with
  `{{px}}-engine-web`, whose `Engine::answer` is `kitchen_web::worker::answer` over a
  `PageRuntime`.
- **The desktop** gets `{{px}}_app_runtime::project_runtime(folder)`, the in-process `Local`, or a
  paired server's `Remote`.
- **The views** sit in kitchen-shell's frame (`ShellSpec`, `WorkspaceSpec`, `Registry`), with
  kitchen-pipeline's `PipelineWorkspace` on `PxHost`: the catalog is `{{px}}-pipeline`'s, an edit
  becomes a session command, a run goes to the runtime through the workbench's view-model, off the
  UI thread.
