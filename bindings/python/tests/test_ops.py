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
    spec = {"schema_version": 1, "nodes": [
        {"id": "b", "op": "scale", "inputs": ["a"]},
        {"id": "a", "op": "scale", "inputs": ["input"]},
    ]}
    assert {{px}}.pipeline.order(json.dumps(spec)) == ["a", "b"]
    spec["nodes"][1]["inputs"] = ["b"]
    with pytest.raises(ValueError, match="cycle"):
        {{px}}.pipeline.order(json.dumps(spec))
