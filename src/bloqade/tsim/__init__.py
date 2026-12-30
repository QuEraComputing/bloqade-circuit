r"""Build circuits for tsim, including circuits with non-Clifford T gates.

- Compile a SQUIN kernel or load circuit instructions from a string.
- Check the number of measurement results per shot before sampling.

Install the `tsim` extra for this example. The `ldpc<3` constraint keeps
the installation compatible with `bloqade-decoders` 0.8.0.

```bash
python -m pip install "bloqade-circuit[tsim]" "ldpc<3"
```

Measure both qubits to get two results per shot.

```python
from bloqade.tsim import Circuit

circuit = Circuit("H 0\nT 0\nCX 0 1\nM 0 1")
print(circuit.num_measurements)  # 2
```
"""

from .circuit import Circuit as Circuit
