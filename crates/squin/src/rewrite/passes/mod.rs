//! Run rewrites as passes over one stage of a pipeline.

mod fold;
mod noise;

pub use noise::NoiseModel;

use kirin::ir::walk::KeepOrderReverseBFS;
use kirin::prelude::*;
use kirin_rewrite::{RewriteDriver, RuleSet};

use crate::ir::Squin;
use crate::rewrite::rules;

/// Remove each pair of gates in a row that multiplies to the identity.
///
/// The result is the number of pairs that the pass removed.
pub fn cancel_gates<S>(
    pipeline: &mut kirin::prelude::Program<S>,
    stage: CompileStage,
) -> Result<usize, StagePassError>
where
    S: StageMeta + HasStageInfo<Squin>,
{
    run(pipeline, stage, &rules::cancel_inverse())
}

/// Replace each run of rotations about one axis by one rotation.
///
/// The result is the number of rotations that the pass removed.
pub fn merge_rotations<S>(
    pipeline: &mut kirin::prelude::Program<S>,
    stage: CompileStage,
) -> Result<usize, StagePassError>
where
    S: StageMeta + HasStageInfo<Squin>,
{
    run(pipeline, stage, &rules::merge_rotations())
}

/// Merge the phase rotations of each graph that act on the same parity of qubits.
///
/// The result is the number of gates that the pass removed.
pub fn fold_phases<S>(
    pipeline: &mut kirin::prelude::Program<S>,
    stage: CompileStage,
) -> Result<usize, StagePassError>
where
    S: StageMeta + HasStageInfo<Squin>,
{
    pipeline.run_pass::<Squin, _, _, _>(stage, fold::apply)
}

/// Add a noise channel after each gate, as `model` says.
///
/// The result is the number of channels that the pass added.
pub fn add_noise<S>(
    pipeline: &mut kirin::prelude::Program<S>,
    stage: CompileStage,
    model: NoiseModel,
) -> Result<usize, StagePassError>
where
    S: StageMeta + HasStageInfo<Squin>,
{
    pipeline.run_pass::<Squin, _, _, _>(stage, |rewriter| noise::apply(rewriter, model))
}

/// Run every gate rule until no rule changes the program.
///
/// The result is the number of rewrites.
pub fn simplify<S>(
    pipeline: &mut kirin::prelude::Program<S>,
    stage: CompileStage,
) -> Result<usize, StagePassError>
where
    S: StageMeta + HasStageInfo<Squin>,
{
    run(pipeline, stage, &rules::gate_rules())
}

/// Run `rules` with Kirin's driver and return the number of rule applications that edited the program.
///
/// The reverse walk seeds each sweep with the users of a gate before the gate
/// itself. The driver skips a statement that an earlier rule erased, and it
/// visits again the users of each statement that a rule changed.
fn run<S>(
    pipeline: &mut kirin::prelude::Program<S>,
    stage: CompileStage,
    rules: &RuleSet<Squin>,
) -> Result<usize, StagePassError>
where
    S: StageMeta + HasStageInfo<Squin>,
{
    let driver = RewriteDriver::new(rules).walk_order::<KeepOrderReverseBFS>();
    let summary = pipeline.run_pass::<Squin, _, _, _>(stage, |rewriter| driver.run(rewriter))?;
    Ok(summary.applied)
}

/// Run the standard optimization passes and return the number of rewrites.
///
/// The order is `simplify`, `fold_phases`, and `simplify` again, because a
/// merged phase can leave a new pair of inverse gates.
pub fn optimize<S>(
    pipeline: &mut kirin::prelude::Program<S>,
    stage: CompileStage,
) -> Result<usize, StagePassError>
where
    S: StageMeta + HasStageInfo<Squin>,
{
    let mut rewrites = 0;
    for pass in [simplify, fold_phases, simplify] {
        rewrites += pass(pipeline, stage)?;
    }
    Ok(rewrites)
}
