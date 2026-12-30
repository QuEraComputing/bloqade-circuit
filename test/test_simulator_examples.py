import re
from importlib import import_module

import pytest


@pytest.mark.parametrize(
    "module, dependency, expected",
    [("bloqade.pyqrack", "lark", "100%"), ("bloqade.tsim", "tsim", "2")],
)
def test_module_example(module, dependency, expected, capsys):
    pytest.importorskip(dependency)
    doc = import_module(module).__doc__
    assert doc, f"Missing module docstring for {module}"
    example = re.search(r"```python\n(.*?)\n```", doc, re.DOTALL)
    assert example is not None, f"Missing Python example for {module}"
    exec(example[1], {})
    assert capsys.readouterr().out.strip() == expected
