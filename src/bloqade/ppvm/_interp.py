# SPDX-FileCopyrightText: 2026 The PPVM Authors
# SPDX-License-Identifier: Apache-2.0

from typing import Self
from dataclasses import field, dataclass

from kirin import interp

from ppvm import GeneralizedTableau


@dataclass
class GeneralizedTableauInterpreter(interp.Interpreter):
    """Apply squin statements to a `ppvm.GeneralizedTableau`."""

    keys = ("generalized_tableau", "main")
    backend: GeneralizedTableau

    rng_seed: int | None = None

    current_qubit_addr: int = field(init=False, default=0)

    def initialize(self) -> Self:
        """Rebuild the tableau and free every qubit address before a run."""
        self = super().initialize()
        self.backend = GeneralizedTableau(
            n_qubits=self.backend.n_qubits,
            min_abs_coeff=self.backend.min_abs_coeff,
            seed=self.rng_seed,
        )
        self.current_qubit_addr = 0
        return self

    def allocate_qubit(self) -> int:
        """Return the next free qubit address.

        Raises:
            ValueError: If every qubit in the tableau is already allocated.
        """
        if self.current_qubit_addr >= self.backend.n_qubits:
            raise ValueError(
                f"Cannot allocate qubit {self.current_qubit_addr}: "
                f"exceeds tableau size {self.backend.n_qubits}. "
                "Increase n_qubits when constructing the simulator."
            )
        addr = self.current_qubit_addr
        self.current_qubit_addr += 1
        return addr
