import json

import numpy as np
import pytest

import {{px}}
{%- if gpu %}
from conftest import RUNTIMES


@pytest.mark.parametrize("runtime", RUNTIMES)
def test_scale_matches_numpy(runtime):
    x = np.random.default_rng(0).standard_normal((3, 1001)).astype(np.float32)
    y = {{px}}.ops.scale(x, factor=0.5, offset=-3.0, runtime=runtime)
    assert y.shape == x.shape
    np.testing.assert_allclose(y, x * 0.5 - 3.0, rtol=1e-6, atol=1e-5)
{%- else %}


def test_scale_matches_numpy():
    x = np.random.default_rng(0).standard_normal((3, 1001))
    y = {{px}}.ops.scale(x, factor=0.5, offset=-3.0)
    assert y.shape == x.shape
    np.testing.assert_allclose(y, x * 0.5 - 3.0, rtol=1e-12)
{%- endif %}


def test_pipeline_order_and_errors():
    pipeline = {
        "version": 1,
        "app": "{{px}}",
        "sources": {"raw": "signal"},
        "nodes": {
            "a": {"op": "{{px}}:scale", "params": {"factor": 2}},
            "b": {"op": "{{px}}:scale"},
        },
        "edges": [["raw", "a.signal"], ["a.signal", "b.signal"]],
        "outputs": {"out": "b.signal"},
    }
    assert {{px}}.pipeline.order(json.dumps(pipeline)) == ["a", "b"]
    assert any(op["id"] == "{{px}}:scale" for op in json.loads({{px}}.pipeline.ops()))
    pipeline["nodes"]["b"]["op"] = "{{px}}:nope"
    with pytest.raises(ValueError):
        {{px}}.pipeline.order(json.dumps(pipeline))
