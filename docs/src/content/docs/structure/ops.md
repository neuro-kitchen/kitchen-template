---
title: Operations
description: "{{px}}-ops: one folder per op family, a host reference, and the device code beside it."
sidebar:
  order: 3
---

`packages/{{px}}/lib/{{px}}-ops` holds every operation, one folder per **family** (a group of ops
that share their types and helpers). `scale` is the worked example:

```
{{px}}-ops/src/
  lib.rs                 pub mod scale;   (one line per family, above `// xtask new-op`)
  scale/
    mod.rs               the parameters (`Scale`, with `Default`) and the public names
    host.rs              the reference on the host: plain Rust over slices
    device.rs            the launch: sizes checked, geometry chosen, the kernel called
    kernels/
      mod.rs             pub mod scale;
      scale.rs           one #[cube] function: scale_kernel
{{px}}-ops/tests/it/
  scale.rs               the device against the host, on every compiled-in runtime
```

| File | Rule |
|---|---|
| `host.rs` | the reference every other version is tested against; also what a build without a GPU runs |
| `device.rs` | takes a CubeCL client and handles; never inspects the device; sizes in 32-bit indices (`kitchen_compute::device_elements`) |
| `kernels/<kernel>.rs` | one `#[cube]` function per file, named after it; never a `kernels.rs` |
| a variant | an optimized version goes in a new file beside the original (`device_tiled.rs`, `kernels/scale_vec4.rs`) behind a selector; the selector's default changes only where the variant was measured faster and at least as accurate |

The project's answer to "does it compute on the GPU" decides which of these exist: without a GPU,
a family is `mod.rs` and `host.rs`.

## Adding an op

```bash
cargo xtask new-op filters            # family `filters`, op `filters`
cargo xtask new-op filters highpass   # op `highpass` in family `filters`
```

It writes the family's files and its test, and registers them. Then:

1. Write `host.rs` first, and its test against values you can check by hand.
2. Write the kernel and `device.rs`; the test compares them with the host on every runtime.
3. Describe the op to kitchen in `{{px}}-pipeline` (its `OpSpec`: ports, parameters, margin) and
   add it to `catalog()` and `engine()` ([Binding to kitchen](../binding/), step 3). From then on
   the app's Pipeline workspace, `{{px}} run`, a server and an agent all have it.
4. Expose it to Python in `packages/python/bindings/{{px}}-py-core/src/ops.rs` if users call it
   directly.
