# SPDX-FileCopyrightText: 2026 The PPVM Authors
# SPDX-License-Identifier: Apache-2.0

from typing import Any, TypeVar, ParamSpec, cast
from dataclasses import field, dataclass

from kirin import ir

from ppvm import GeneralizedTableau
from bloqade.device import AbstractSimulatorTask, AbstractSimulatorDevice
from bloqade.analysis.address import UnknownReg, UnknownQubit, AddressAnalysis

from ._interp import GeneralizedTableauInterpreter

RetType = TypeVar("RetType")
Param = ParamSpec("Param")


@dataclass
class GeneralizedTableauSimulatorTask(
    AbstractSimulatorTask[Param, RetType, GeneralizedTableau]
):
    """A squin kernel bound to a `GeneralizedTableauInterpreter`."""

    generalized_tableau_interp: GeneralizedTableauInterpreter

    def run(self) -> RetType:
        """Run the kernel on a fresh tableau and return its result."""
        _, ret = self.generalized_tableau_interp.run(
            self.kernel,
            *self.args,
            **self.kwargs,
        )
        return cast(RetType, ret)

    @property
    def state(self) -> GeneralizedTableau:
        """The tableau as of the last run."""
        return self.generalized_tableau_interp.backend


@dataclass
class GeneralizedTableauSimulator(
    AbstractSimulatorDevice[GeneralizedTableauSimulatorTask]
):
    """Simulate squin kernels with `ppvm.GeneralizedTableau`.

    `reset` returns lost and leaked qubits to |0>, following ppvm. The PyQrack
    simulators leave lost qubits lost (bloqade-circuit#938).

    Args:
        n_qubits: Minimum tableau size. The tableau has at least as many qubits
            as address analysis counts, and its size is fixed: allocating more
            qubits raises `ValueError`. Required when address analysis can't
            resolve every qubit.
        options: Keyword arguments for `ppvm.GeneralizedTableau`:
            `min_abs_coeff` and `seed`. Each run starts from a fresh tableau
            built with these options.
    """

    n_qubits: int | None = None
    options: dict[str, Any] = field(default_factory=dict)

    def task(
        self,
        kernel: ir.Method[Param, RetType],
        args: tuple[Any, ...] = (),
        kwargs: dict[str, Any] | None = None,
    ):
        """Prepare `kernel` to run on a tableau sized to fit its qubits.

        Raises:
            ValueError: If `n_qubits` isn't positive, or if it's `None` and
                address analysis can't resolve every qubit or finds none.
        """
        address_analysis = AddressAnalysis(dialects=kernel.dialects)
        frame, _ = address_analysis.run(kernel)

        # An unresolved `qalloc(n)` is plain `Unknown`, so it shows up only as a
        # zero qubit count.
        if self.n_qubits is None and (
            address_analysis.qubit_count == 0
            or any(
                isinstance(a, (UnknownQubit, UnknownReg))
                for a in frame.entries.values()
            )
        ):
            raise ValueError(
                "All addresses must be resolved. Or set n_qubits to a positive integer."
            )

        if self.n_qubits is not None and self.n_qubits <= 0:
            raise ValueError(
                f"n_qubits must be a positive integer, got {self.n_qubits}."
            )

        n_qubits = max(self.n_qubits or 0, address_analysis.qubit_count)

        tableau_options = dict(self.options)
        seed = tableau_options.pop("seed", None)
        tab = GeneralizedTableau(n_qubits=n_qubits, seed=seed, **tableau_options)
        interp = GeneralizedTableauInterpreter(
            kernel.dialects, backend=tab, rng_seed=seed
        )
        return GeneralizedTableauSimulatorTask(kernel, args, kwargs or {}, interp)
