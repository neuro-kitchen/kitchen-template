"""{{px}}: {{description}}.
{%- if gpu %}

Modules mirror the Rust crates: ``{{px}}.runtime`` chooses the compute runtime, ``{{px}}.ops`` runs
operations on the device, ``{{px}}.pipeline`` lists the operations and checks pipelines (kitchen's JSON format),
``{{px}}.{{domain}}`` is the domain.
{%- else %}

Modules mirror the Rust crates: ``{{px}}.ops`` runs operations, ``{{px}}.pipeline`` lists the
operations and checks pipelines (kitchen's JSON format), ``{{px}}.{{domain}}`` is the domain.
{%- endif %}
"""

import sys

from {{px}} import _native
from {{px}}._native import __version__

# The extension's submodules, importable as `{{px}}.runtime` and `from {{px}}.ops import scale`
for _name in ("runtime", "ops", "pipeline", "{{domain}}"):
    if hasattr(_native, _name):
        _module = getattr(_native, _name)
        sys.modules[f"{__name__}.{_name}"] = _module
        globals()[_name] = _module

__all__ = ["__version__", {% if gpu %}"runtime", {% endif %}"ops", "pipeline"]
