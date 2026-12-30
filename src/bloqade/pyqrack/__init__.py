"""Simulate Bloqade kernels locally with PyQrack.

- Run a kernel to get its return value.
- Inspect the final state vector or the probability of each bit string.

Install the `qasm2` extra for this example. The `ldpc<3` constraint keeps
the installation compatible with `bloqade-decoders` 0.8.0.

```bash
python -m pip install "bloqade-circuit[qasm2]" "ldpc<3"
```

The X gate flips the qubit from `0` to `1`.

```python
from bloqade import qasm2
from bloqade.pyqrack import StackMemorySimulator

flip = qasm2.loads("OPENQASM 2.0; qreg q[1]; x q[0];")
probabilities = StackMemorySimulator().state_vector_histogram(flip)
print(f"{probabilities['1']:.0%}")  # 100%
```
"""

from .reg import (
    CBitRef as CBitRef,
    CRegister as CRegister,
    QubitState as QubitState,
    PyQrackQubit as PyQrackQubit,
    MeasurementResultValue as MeasurementResultValue,
)
from .base import (
    StackMemory as StackMemory,
    DynamicMemory as DynamicMemory,
    PyQrackInterpreter as PyQrackInterpreter,
)
from .task import PyQrackSimulatorTask as PyQrackSimulatorTask

# NOTE: The following import is for registering the method tables
from .noise import native as native
from .qasm2 import uop as uop, core as core, glob as glob, parallel as parallel
from .squin import gate as gate, noise as noise, qubit as qubit, annotate as annotate
from .device import (
    StackMemorySimulator as StackMemorySimulator,
    DynamicMemorySimulator as DynamicMemorySimulator,
)
from .native import NativeMethods as NativeMethods
from .target import PyQrack as PyQrack
