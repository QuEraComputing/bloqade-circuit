//! Draw the qubit statements, the gates, the noise channels and the questions about a measurement result.

use kirin_interpreter::dialect::Interpretable;

use crate::emit::dot::{DotEmitter, DotError, EmitDot};
use crate::ir::dialects::gate::*;
use crate::ir::dialects::measurement::{IsLost, IsOne, IsZero};
use crate::ir::dialects::noise::*;
use crate::ir::dialects::qubit::{Alloc, Free, Measure, Reset};

rules! {
    Alloc => |_this, emitter| emitter.node("alloc", &[]);
    // A freed qubit ends its wire, which the picture already shows.
    Free => |_this, emitter| emitter.hide("free", None);
    Measure => |_this, emitter| emitter.node("measure", &[]);
    Reset => |_this, emitter| emitter.node("reset", &[]);
    Pauli => |this, emitter| emitter.node(pauli(this.name), &[]);
    H => |_this, emitter| emitter.node("h", &[]);
    Root => |this, emitter| emitter.node(root(this.name), &[]);
    Rotation => |this, emitter| emitter.node(rotation(this.name), &[this.angle]);
    Controlled => |this, emitter| emitter.node(controlled(this.name), &[]);
    Swap => |_this, emitter| emitter.node("swap", &[]);
    Ccz => |_this, emitter| emitter.node("ccz", &[]);
    U3 => |this, emitter| emitter.node("u3", &[this.theta, this.phi, this.lam]);
    PhasedXZ => |this, emitter| {
        let angles = [this.x_exponent, this.z_exponent, this.axis_phase_exponent];
        emitter.node("phased_xz", &angles)
    };
    Depolarize => |this, emitter| emitter.node("depolarize", &[this.p]);
    Depolarize2 => |this, emitter| emitter.node("depolarize2", &[this.p]);
    PauliChannel => |this, emitter| emitter.node("pauli_channel", &[this.px, this.py, this.pz]);
    QubitLoss => |this, emitter| emitter.node("qubit_loss", &[this.p]);
    PauliChannel2 => |this, emitter| emitter.node("pauli_channel2", &this.probabilities);
    QubitLeakage => |this, emitter| emitter.node("qubit_leakage", &[this.p0, this.p1]);
    CorrelatedLoss => |this, emitter| emitter.node("correlated_loss", &[this.p]);
    IsZero => |_this, emitter| emitter.fold("is_zero", |texts| format!("{} = 0", texts[0]));
    IsOne => |_this, emitter| emitter.fold("is_one", |texts| format!("{} = 1", texts[0]));
    IsLost => |_this, emitter| emitter.fold("is_lost", |texts| format!("{} lost", texts[0]));
}

/// Return the keyword of the Pauli gate `name`.
fn pauli(name: PauliName) -> &'static str {
    match name {
        PauliName::X => "x",
        PauliName::Y => "y",
        PauliName::Z => "z",
    }
}

/// Return the keyword of the root gate `name`.
fn root(name: RootName) -> &'static str {
    match name {
        RootName::S => "s",
        RootName::SDag => "s_dag",
        RootName::T => "t",
        RootName::TDag => "t_dag",
        RootName::SqrtX => "sqrt_x",
        RootName::SqrtXDag => "sqrt_x_dag",
        RootName::SqrtY => "sqrt_y",
        RootName::SqrtYDag => "sqrt_y_dag",
    }
}

/// Return the keyword of the rotation gate `name`.
fn rotation(name: RotationName) -> &'static str {
    match name {
        RotationName::Rx => "rx",
        RotationName::Ry => "ry",
        RotationName::Rz => "rz",
    }
}

/// Return the keyword of the controlled gate `name`.
fn controlled(name: ControlledName) -> &'static str {
    match name {
        ControlledName::CX => "cx",
        ControlledName::CY => "cy",
        ControlledName::CZ => "cz",
    }
}
