//! Write each squin gate as one ppvm circuit instruction, or as a short sequence if ppvm has no instruction for it.

use kirin_interpreter::dialect::Interpretable;

use crate::emit::ppvm::{EmitPpvm, PpvmEmitter, PpvmError};
use crate::ir::dialects::gate::*;

impl<'a> Interpretable<PpvmEmitter<'a>, EmitPpvm> for Pauli {
    fn interpret(&self, emitter: &mut PpvmEmitter<'a>) -> Result<(), PpvmError> {
        let name = match self.name {
            PauliName::X => "x",
            PauliName::Y => "y",
            PauliName::Z => "z",
        };
        emitter.gate(self, name, &[])
    }
}

impl<'a> Interpretable<PpvmEmitter<'a>, EmitPpvm> for H {
    fn interpret(&self, emitter: &mut PpvmEmitter<'a>) -> Result<(), PpvmError> {
        emitter.gate(self, "h", &[])
    }
}

impl<'a> Interpretable<PpvmEmitter<'a>, EmitPpvm> for Root {
    fn interpret(&self, emitter: &mut PpvmEmitter<'a>) -> Result<(), PpvmError> {
        let name = match self.name {
            RootName::S => "s",
            RootName::SDag => "s_adj",
            RootName::T => "t",
            // ppvm spells the adjoint of `t` as `tadj`, and the other adjoints with `_adj`.
            RootName::TDag => "tadj",
            RootName::SqrtX => "sqrt_x",
            RootName::SqrtXDag => "sqrt_x_adj",
            RootName::SqrtY => "sqrt_y",
            RootName::SqrtYDag => "sqrt_y_adj",
        };
        emitter.gate(self, name, &[])
    }
}

impl<'a> Interpretable<PpvmEmitter<'a>, EmitPpvm> for Rotation {
    fn interpret(&self, emitter: &mut PpvmEmitter<'a>) -> Result<(), PpvmError> {
        let name = match self.name {
            RotationName::Rx => "rx",
            RotationName::Ry => "ry",
            RotationName::Rz => "rz",
        };
        emitter.gate(self, name, &[self.angle])
    }
}

impl<'a> Interpretable<PpvmEmitter<'a>, EmitPpvm> for U3 {
    fn interpret(&self, emitter: &mut PpvmEmitter<'a>) -> Result<(), PpvmError> {
        emitter.gate(self, "u3", &[self.theta, self.phi, self.lam])
    }
}

/// Write `phased_xz(x, z, a)` as `rz(-a)`, then `rx(x)`, then `rz(a + z)`.
impl<'a> Interpretable<PpvmEmitter<'a>, EmitPpvm> for PhasedXZ {
    fn interpret(&self, emitter: &mut PpvmEmitter<'a>) -> Result<(), PpvmError> {
        let qubit = emitter.operands(self)?[0];
        let (x, z, a) = (self.x_exponent, self.z_exponent, self.axis_phase_exponent);
        emitter.rotation("rz", qubit, &[(a, -1.0)])?;
        emitter.rotation("rx", qubit, &[(x, 1.0)])?;
        emitter.rotation("rz", qubit, &[(a, 1.0), (z, 1.0)])?;
        emitter.continue_qubits(self)
    }
}

/// Write `swap` as three `cnot` gates, with the middle one reversed.
impl<'a> Interpretable<PpvmEmitter<'a>, EmitPpvm> for Swap {
    fn interpret(&self, emitter: &mut PpvmEmitter<'a>) -> Result<(), PpvmError> {
        let qubits = emitter.operands(self)?;
        let reversed = [qubits[1], qubits[0]];
        emitter.qubit_instruction("cnot", &qubits);
        emitter.qubit_instruction("cnot", &reversed);
        emitter.qubit_instruction("cnot", &qubits);
        emitter.continue_qubits(self)
    }
}

/// Write `ccz` as six `cnot` gates and seven `t` or `tadj` gates.
///
/// ppvm has no `ccz`. The sequence is the Toffoli decomposition of Nielsen
/// and Chuang, Figure 4.9, without its two Hadamard gates on the target.
impl<'a> Interpretable<PpvmEmitter<'a>, EmitPpvm> for Ccz {
    fn interpret(&self, emitter: &mut PpvmEmitter<'a>) -> Result<(), PpvmError> {
        let q = emitter.operands(self)?;
        let (a, b, c) = (q[0], q[1], q[2]);
        let steps: [(&str, &[_]); 13] = [
            ("cnot", &[b, c]),
            ("tadj", &[c]),
            ("cnot", &[a, c]),
            ("t", &[c]),
            ("cnot", &[b, c]),
            ("tadj", &[c]),
            ("cnot", &[a, c]),
            ("t", &[b]),
            ("t", &[c]),
            ("cnot", &[a, b]),
            ("t", &[a]),
            ("tadj", &[b]),
            ("cnot", &[a, b]),
        ];
        for (name, qubits) in steps {
            emitter.qubit_instruction(name, qubits);
        }
        emitter.continue_qubits(self)
    }
}

/// Write `cx` as `cnot`, `cz` as `cz`, and `cy` as `s_adj` on the target, `cnot`, and `s` on the target.
///
/// ppvm has no `cy`. The phase gates turn the Y axis of the target into its
/// X axis and back, so `cy = s · cnot · s_adj` on the target.
impl<'a> Interpretable<PpvmEmitter<'a>, EmitPpvm> for Controlled {
    fn interpret(&self, emitter: &mut PpvmEmitter<'a>) -> Result<(), PpvmError> {
        match self.name {
            ControlledName::CX => emitter.gate(self, "cnot", &[]),
            ControlledName::CZ => emitter.gate(self, "cz", &[]),
            ControlledName::CY => {
                let qubits = emitter.operands(self)?;
                let target = &qubits[1..];
                emitter.qubit_instruction("s_adj", target);
                emitter.qubit_instruction("cnot", &qubits);
                emitter.qubit_instruction("s", target);
                emitter.continue_qubits(self)
            }
        }
    }
}
