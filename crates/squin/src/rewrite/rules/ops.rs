//! Give each gate name a constructor that a rewrite pattern can name.
//!
//! In a pattern, `op![Pauli::x(w)]` calls `Pauli::new_x(w, result)`. Kirin's
//! matcher compares every field of a statement, the name included, so the
//! pattern matches `x` and no other Pauli gate. One struct holds a family of
//! gates, so this file writes one constructor for each name of the family.

use kirin::prelude::{ResultValue, SSAValue};

use crate::ir::dialects::gate::*;

/// Write a constructor for each name of a one-qubit gate family.
macro_rules! one_qubit {
    ($gate:ident, $names:ident { $($constructor:ident => $name:ident),+ $(,)? }) => {
        impl $gate {
            $(pub(super) fn $constructor(qubit: SSAValue, qubit_out: ResultValue) -> Self {
                Self { name: $names::$name, qubit, qubit_out }
            })+
        }
    };
}

one_qubit!(Pauli, PauliName { new_x => X, new_y => Y, new_z => Z });

one_qubit!(Root, RootName {
    new_s => S,
    new_s_dag => SDag,
    new_t => T,
    new_t_dag => TDag,
    new_sqrt_x => SqrtX,
    new_sqrt_x_dag => SqrtXDag,
    new_sqrt_y => SqrtY,
    new_sqrt_y_dag => SqrtYDag,
});

/// Write a constructor for each rotation axis.
macro_rules! rotations {
    ($($constructor:ident => $name:ident),+) => {
        impl Rotation {
            $(pub(super) fn $constructor(angle: SSAValue, qubit: SSAValue, qubit_out: ResultValue) -> Self {
                Self { name: RotationName::$name, angle, qubit, qubit_out }
            })+
        }
    };
}

rotations!(new_rx => Rx, new_ry => Ry, new_rz => Rz);

/// Write a constructor for each controlled gate.
macro_rules! controlled {
    ($($constructor:ident => $name:ident),+) => {
        impl Controlled {
            $(pub(super) fn $constructor(
                control: SSAValue,
                target: SSAValue,
                control_out: ResultValue,
                target_out: ResultValue,
            ) -> Self {
                Self { name: ControlledName::$name, control, target, control_out, target_out }
            })+
        }
    };
}

controlled!(new_cx => CX, new_cy => CY, new_cz => CZ);
