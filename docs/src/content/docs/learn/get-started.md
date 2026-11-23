---
title: Get started
description: Install {{px}}, check your devices, run a first operation.
---

```bash
pip install {{px}}
{{px}} doctor           # runtimes compiled in, and which work on this machine
```

```python
import numpy as np
import {{px}}

print({{px}}.runtime.available())
y = {{px}}.ops.scale(np.arange(8, dtype=np.float32), factor=0.5, offset=-1.0)
```

The device is chosen at run time: `{{px}}.runtime.set("cuda")`, a `runtime=` argument, or the
`{{PX}}_RUNTIME` environment variable (`wgpu`, `cuda`, `hip`, `cpu`).
