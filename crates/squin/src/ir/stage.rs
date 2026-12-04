//! Define the stages of a squin program and the program type.

use kirin::prelude::*;
use kirin_interpreter::InterpDispatch;

use crate::ir::Squin;

/// Hold one stage of a squin program.
///
/// The text `stage @kernel` declares a stage in `Squin`.
#[derive(Debug, StageMeta, ParseDispatch, InterpDispatch, RenderDispatch)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum SquinStage {
    #[stage(name = "kernel")]
    Kernel(StageInfo<Squin>),
}

impl SquinStage {
    /// Return the stage if its language is `Squin`.
    pub fn squin(&self) -> Option<&StageInfo<Squin>> {
        match self {
            SquinStage::Kernel(stage) => Some(stage),
        }
    }

    /// Return the stage for a change if its language is `Squin`.
    pub fn squin_mut(&mut self) -> Option<&mut StageInfo<Squin>> {
        match self {
            SquinStage::Kernel(stage) => Some(stage),
        }
    }
}

/// Hold the stages of a squin program.
pub type Program = kirin::prelude::Program<SquinStage>;
