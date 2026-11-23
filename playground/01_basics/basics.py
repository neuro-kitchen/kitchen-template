{%- if gpu -%}
"""01 basics: choose a runtime, run an operation, compare it with NumPy."""

import time

import numpy as np

import {{px}}

print("runtimes here:", {{px}}.runtime.available())
print("using:", {{px}}.runtime.current())

x = np.random.default_rng(0).standard_normal((32, 1_000_000)).astype(np.float32)
start = time.perf_counter()
y = {{px}}.ops.scale(x, factor=0.5, offset=-3.0)
elapsed = time.perf_counter() - start

error = np.abs(y - (x * 0.5 - 3.0)).max()
print(f"scale of {x.size:,} values: {elapsed * 1e3:.1f} ms (first call compiles the kernel), max error {error:.2e}")
{%- else -%}
"""01 basics: run an operation, compare it with NumPy."""

import numpy as np

import {{px}}

x = np.random.default_rng(0).standard_normal((32, 100_000))
y = {{px}}.ops.scale(x, factor=0.5, offset=-3.0)
error = np.abs(y - (x * 0.5 - 3.0)).max()
print(f"scale of {x.size:,} values, max error {error:.2e}")
{%- endif %}
