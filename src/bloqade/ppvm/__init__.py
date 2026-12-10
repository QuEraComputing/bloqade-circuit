# SPDX-FileCopyrightText: 2026 The PPVM Authors
# SPDX-License-Identifier: Apache-2.0

"""Run squin kernels on the generalized-tableau simulator from `bloqade-ppvm`.

Requires the `ppvm` extra: `pip install "bloqade-circuit[ppvm]"`.
"""

try:
    import ppvm as _ppvm  # noqa: F401
except ImportError as error:
    raise ImportError(
        "bloqade.ppvm requires bloqade-ppvm. "
        'Install with: pip install "bloqade-circuit[ppvm]".'
    ) from error

from .impls import gate as gate, noise as noise, annotate as annotate
from .device import (
    GeneralizedTableauSimulator as GeneralizedTableauSimulator,
    GeneralizedTableauSimulatorTask as GeneralizedTableauSimulatorTask,
)
from ._interp import GeneralizedTableauInterpreter as GeneralizedTableauInterpreter
