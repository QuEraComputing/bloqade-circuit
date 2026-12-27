"""Build quantum circuits in Python with SQUIN.

- Allocate qubits and apply gates to individual qubits or whole registers.
- Add noise channels to model errors.
- Measure qubits and return the results.

Decorate a Python function with `@squin.kernel` to compile it into a circuit.
This example prints the instructions that prepare and measure a Bell pair.

```python
from bloqade import squin


@squin.kernel
def bell_pair():
    q = squin.qalloc(2)
    squin.h(q[0])
    squin.cx(q[0], q[1])
    return squin.broadcast.measure(q)


bell_pair.print()
```
"""

from bloqade.decoders.dialects import annotate as annotate
from bloqade.decoders.dialects.annotate import (
    set_detector as set_detector,
    set_observable as set_observable,
)

from . import (
    gate as gate,
    noise as noise,
    analysis as analysis,
)
from .. import qubit as qubit
from ..qubit import (
    reset as reset,
    is_one as is_one,
    qalloc as qalloc,
    is_lost as is_lost,
    is_zero as is_zero,
    measure as measure,
)
from .groups import kernel as kernel
from .stdlib.simple import (
    h as h,
    s as s,
    t as t,
    x as x,
    y as y,
    z as z,
    cx as cx,
    cy as cy,
    cz as cz,
    rx as rx,
    ry as ry,
    rz as rz,
    u3 as u3,
    ccz as ccz,
    cnot as cnot,
    swap as swap,
    s_adj as s_adj,
    shift as shift,
    t_adj as t_adj,
    sqrt_x as sqrt_x,
    sqrt_y as sqrt_y,
    sqrt_z as sqrt_z,
    bit_flip as bit_flip,
    phased_xz as phased_xz,
    depolarize as depolarize,
    qubit_loss as qubit_loss,
    sqrt_x_adj as sqrt_x_adj,
    sqrt_y_adj as sqrt_y_adj,
    sqrt_z_adj as sqrt_z_adj,
    depolarize2 as depolarize2,
    qubit_leakage as qubit_leakage,
    correlated_qubit_loss as correlated_qubit_loss,
    two_qubit_pauli_channel as two_qubit_pauli_channel,
    single_qubit_pauli_channel as single_qubit_pauli_channel,
)
from .analysis.fidelity import impls as impls
from .analysis.validation.simple_nocloning import (  # noqa: F401
    impls as simple_nocloning_impls,
)

# NOTE: it's important to keep these imports here since they import squin.kernel
# we skip isort here
from .stdlib import (  # isort: skip
    broadcast as broadcast,
)
