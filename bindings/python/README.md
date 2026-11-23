# {{px}} (Python)

{{description}}, from Python. The device is chosen at run time: `{{px}}.runtime.set("cuda")`, a
`runtime=` argument, or `{{PX}}_RUNTIME`.

```python
import numpy as np
import {{px}}

print({{px}}.runtime.available())          # e.g. ['cuda', 'wgpu', 'cpu']
y = {{px}}.ops.scale(np.arange(8, dtype=np.float32), factor=0.5, offset=-1.0)
```

Development: `uv run --project ../.. maturin develop --profile validate` here, then
`uv run pytest bindings/python/tests` at the repository root.
