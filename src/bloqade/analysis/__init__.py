"""Inspect a quantum circuit without running it.

- Track qubit addresses and measurement IDs.
- Count operations in the compiled circuit.
- Estimate how noise affects gate fidelity and qubit survival.

`AddressAnalysis` counts all three qubits across two allocations.

```python
from bloqade import squin
from bloqade.analysis.address import AddressAnalysis


@squin.kernel
def circuit():
    data = squin.qalloc(2)
    ancilla = squin.qalloc(1)
    squin.cx(data[0], ancilla[0])


analysis = AddressAnalysis(circuit.dialects)
analysis.run(circuit)
print(analysis.qubit_count)  # 3
```
"""
