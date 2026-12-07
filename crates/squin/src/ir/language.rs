//! Compose the squin language from the squin dialects and Kirin's own statements.

use kirin::prelude::*;
use kirin_arith::Arith;
use kirin_bitwise::Bitwise;
use kirin_cmp::Cmp;
use kirin_constant::Constant;
use kirin_function::Call;
use kirin_interpreter::Interpretable;

use crate::ir::dialects::{control, gate, measurement, noise, qubit, register, tensor};
use crate::ir::dialects::{
    control::Control, gate::Gate, kernel::Kernel, measurement::MeasurementOp, noise::NoiseOp,
    qubit::QubitOp, register::RegisterOp, tensor::TensorOp,
};
use crate::ir::macros::delegate;
use crate::ir::traits::Threads;
use crate::ir::types::{Scalar, SquinType};

/// Hold one statement of a squin kernel.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Dialect, HasParser, PrettyPrint, Interpretable)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[kirin(builders, type = SquinType)]
pub enum Squin {
    #[wraps]
    Kernel(Kernel),
    #[wraps]
    Constant(Constant<Scalar, SquinType>),
    #[wraps]
    Arith(Arith<SquinType>),
    #[wraps]
    Cmp(Cmp<SquinType>),
    #[wraps]
    Bitwise(Bitwise<SquinType>),
    #[wraps]
    Call(Call<SquinType>),
    #[wraps(lift_project_from(qubit::Alloc, qubit::Free, qubit::Measure, qubit::Reset))]
    Qubit(QubitOp),
    #[wraps(lift_project_from(
        register::AllocRegister,
        register::FreeRegister,
        register::Pack,
        register::Split,
        register::Join,
        register::LengthOf,
        register::MeasureRegister,
        register::Borrow,
        register::Release,
        register::Replace
    ))]
    Register(RegisterOp),
    #[wraps(lift_project_from(
        gate::Pauli,
        gate::H,
        gate::Root,
        gate::Rotation,
        gate::Controlled,
        gate::Swap,
        gate::Ccz,
        gate::U3,
        gate::PhasedXZ
    ))]
    Gate(Gate),
    #[wraps(lift_project_from(
        noise::Depolarize,
        noise::Depolarize2,
        noise::PauliChannel,
        noise::PauliChannel2,
        noise::QubitLoss,
        noise::QubitLeakage,
        noise::CorrelatedLoss
    ))]
    Noise(NoiseOp),
    #[wraps(lift_project_from(measurement::IsZero, measurement::IsOne, measurement::IsLost))]
    Measurement(MeasurementOp),
    #[wraps(lift_project_from(
        tensor::New,
        tensor::Get,
        tensor::Set,
        tensor::Len,
        tensor::Offset,
        tensor::TensorUpdate
    ))]
    Tensor(TensorOp),
    #[wraps(lift_project_from(control::If, control::For, control::While))]
    Control(Control),
}

delegate!(Squin {
    Kernel,
    Constant,
    Arith,
    Cmp,
    Bitwise,
    Call,
    Qubit,
    Register,
    Gate,
    Noise,
    Measurement,
    Tensor,
    Control,
});

/// Give the generic code of the crate the facts it needs about a statement.
pub trait Language: Dialect<Type = SquinType> + Threads {
    /// Return the kernel that this statement defines, if it is a kernel.
    fn kernel(&self) -> Option<&Kernel>;

    /// Return the statement if it is a `call`, which runs another kernel of the same stage.
    fn call(&self) -> Option<&Call<SquinType>>;

    fn integer_constant(&self) -> Option<i64> {
        None
    }
}

impl Language for Squin {
    fn kernel(&self) -> Option<&Kernel> {
        match self {
            Self::Kernel(kernel) => Some(kernel),
            _ => None,
        }
    }

    fn call(&self) -> Option<&Call<SquinType>> {
        match self {
            Self::Call(call) => Some(call),
            _ => None,
        }
    }

    fn integer_constant(&self) -> Option<i64> {
        match self {
            Self::Constant(Constant {
                value: Scalar::Number(kirin_arith::ArithValue::I64(n)),
                ..
            }) => Some(*n),
            _ => None,
        }
    }
}
