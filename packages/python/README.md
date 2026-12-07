# {{px}} (Python)

{{description}}, from Python.
{%- if gpu %} The device is chosen at run time: `{{px}}.runtime.set("cuda")`, a
`runtime=` argument, or `{{PX}}_RUNTIME`.
{%- endif %}

```python
import numpy as np
import {{px}}
{%- if gpu %}

print({{px}}.runtime.available())          # e.g. ['cuda', 'wgpu', 'cpu']
y = {{px}}.ops.scale(np.arange(8, dtype=np.float32), factor=0.5, offset=-1.0)
{%- else %}
y = {{px}}.ops.scale(np.arange(8.0), factor=0.5, offset=-1.0)
{%- endif %}
```

Development: `uv run --project ../.. maturin develop --profile validate` here, then
`uv run pytest packages/python/tests` at the repository root.

The crates are in `bindings/`: `{{px}}-py` (the one extension module), `{{px}}-py-core` (the
library's modules) and `{{px}}-py-{{domain}}` (the field's).
