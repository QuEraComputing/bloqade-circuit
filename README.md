# Welcome to Bloqade Circuit -- A component package of QuEra's Neutral Atom SDK

[![CI](https://github.com/QuEraComputing/bloqade-circuit/actions/workflows/ci.yml/badge.svg)](https://github.com/QuEraComputing/bloqade-circuit/actions/workflows/ci.yml)
[![codecov](https://codecov.io/gh/QuEraComputing/bloqade-circuit/graph/badge.svg?token=BpHsAYuzdo)](https://codecov.io/gh/QuEraComputing/bloqade-circuit)
[![Supported Python versions](https://img.shields.io/pypi/pyversions/bloqade-circuit.svg?color=%2334D058)](https://pypi.org/project/bloqade-circuit)
[![Documentation](https://img.shields.io/badge/Documentation-6437FF)](https://bloqade.quera.com/)
[![DOI](https://zenodo.org/badge/629628885.svg)](https://zenodo.org/doi/10.5281/zenodo.11114109)


Bloqade is a Python SDK for neutral atom quantum computing. It provides a set of embedded domain-specific languages (eDSLs) for programming neutral atom quantum computers. Bloqade is designed to be a high-level, user-friendly SDK that abstracts away the complexities of neutral atom quantum computing, allowing users to focus on developing quantum algorithms and compilation strategies for neutral atom quantum computers.

Bloqade-circuit provides the core components of representing quantum circuits for bloqade.

> [!IMPORTANT]
>
> This project is in the early stage of development. API and features are subject to change.

## Installation

### Install via `uv` (Recommended)

```py
uv add bloqade-circuit
```

## Inspect a kernel

[Run the example notebook](docs/kernel-views.ipynb) to explore measurement
feedback, jump between circuit paths and inspect a Kirin method. Run
`uv sync --frozen` from this checkout and select its `.venv` as the notebook kernel.

`visual.draw` reads an existing Kirin method. It neither reruns the decorator
nor executes the program. A gate kernel opens on **Circuit** with an **IR**
tab. Other methods open directly on **IR**.

```python
from bloqade import squin, visual

@squin.kernel
def feedback():
    q = squin.qalloc(3)
    squin.h(q[0])
    if squin.is_one(squin.measure(q[0])):
        squin.x(q[1])
    else:
        squin.z(q[1])
    for i in range(2):
        squin.cx(q[i], q[2])
    return squin.broadcast.measure(q)

view = visual.draw(feedback)
view.save("feedback.html")
view  # Display in a trusted notebook
```

![A measurement controls the X gate on the second qubit, followed by two loop iterations.](docs/kernel-feedback.png)

Open the saved file in a browser with JavaScript enabled. No server or
network connection is needed. The file contains program details and constants.

- **Circuit** supports SQuIN and native gate dialects. Click a condition to
  change branches, enter a path number to jump directly, or compare up to four
  paths at a time. Paths represent structural choices. Repeated checks on the
  same value can produce infeasible combinations. Known loops repeat with
  their own wire bindings. An unknown trip count shows one illustrative body.
  Click a subroutine to unfold it. Gate parameters are the stored IR operands.
- **IR** shows the method, its root statement, regions, blocks and statements.
  Click a statement for its owner, neighbors, attributes, types and users.
  Select a value to follow its definition.
- For a single view, use `visual.circuit(feedback)` or
  `visual.pretty_print(feedback)`. Both support `.save(...)` and `.to_html()`.

The circuit preview flags incomplete results such as unsupported operations,
unresolved wires and loops that exceed its limits. It bounds the traversal to
256 wires, 256 items per known loop, 10,000 gates, 20,000 statement visits
and 40 levels of nesting. Inspect the IR for the original structure.

## Documentation

The documentation is available at [https://bloqade.quera.com/latest/](https://bloqade.quera.com/latest/). We are at an early stage of completing the documentation with more details and examples, so comments and contributions are most welcome!

## Contributing

We welcome contributions! Please check the [contribution guidelines](https://bloqade.quera.com/latest/contrib/) for a detailed guide.

> [!NOTE]
>
> We welcome contributions that use AI assistance. However, **we ask that first-time contributors do not submit AI-generated PRs**.

## License

Apache License 2.0 with LLVM Exceptions
