{%- if gpu -%}
"""Shared test settings.

``RUNTIMES``: the usable runtimes, limited by ``{{PX}}_TEST_RUNTIMES`` (comma-separated names) when
it is set, as the Rust tests do (``ComputeTarget::for_tests``): CI machines have CUDA compiled in
but no GPU.
"""

import os

import {{px}}


def selected_runtimes() -> list[str]:
    available = {{px}}.runtime.available()
    wanted = [n.strip() for n in os.environ.get("{{PX}}_TEST_RUNTIMES", "").split(",") if n.strip()]
    if not wanted:
        return available
    unknown = set(wanted) - {"wgpu", "cuda", "hip", "cpu"}
    if unknown:
        raise ValueError(f"{{PX}}_TEST_RUNTIMES: unknown runtime(s) {sorted(unknown)}")
    return [r for r in available if r in wanted]


RUNTIMES = selected_runtimes()

if RUNTIMES:
    {{px}}.runtime.set(RUNTIMES[0])
{%- else -%}
"""Shared test settings (none yet)."""
{%- endif %}
