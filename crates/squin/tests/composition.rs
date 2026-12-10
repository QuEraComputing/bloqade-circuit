//! Check that another language can wrap the squin dialects.
//!
//! The language holds only the squin kernel, qubit and gate dialects. It must use `SquinType`, because every statement of one Kirin
//! language shares one type.

use kirin::prelude::*;
use squin::ir::dialects::kernel::Kernel;
use squin::ir::dialects::{gate, qubit};
use squin::{SquinType, Threads};

/// Combine the squin gate and qubit dialects with the squin kernel.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Dialect, HasParser, PrettyPrint)]
#[kirin(builders, type = SquinType)]
enum SmallLanguage {
    #[wraps]
    Kernel(Kernel),
    #[wraps(lift_project_from(qubit::Alloc, qubit::Free, qubit::Measure, qubit::Reset))]
    Qubit(qubit::QubitOp),
    #[wraps]
    Gate(gate::Gate),
}

const PROGRAM: &str = "stage @small fn @main() -> Bool;
specialize @small fn @main() -> Bool digraph ^main() {
  %a0 = alloc;
  %a1 = h %a0;
  %bit = measure Z %a1;
  yield %bit;
}
";

#[test]
fn another_language_parses_and_prints_the_squin_statements() {
    let mut pipeline: kirin::prelude::Program<StageInfo<SmallLanguage>> =
        kirin::prelude::Program::new();
    pipeline.parse(PROGRAM).expect("the program parses");
    let printed = pipeline.sprint();
    assert!(printed.contains("%a1 = h %a0;"), "{printed}");
    assert!(printed.contains("%bit = measure Z %a1;"), "{printed}");
    let mut reparsed: kirin::prelude::Program<StageInfo<SmallLanguage>> =
        kirin::prelude::Program::new();
    reparsed.parse(&printed).expect("the printed text parses");
    assert_eq!(printed, reparsed.sprint());
}

#[test]
fn the_builders_give_the_fixed_result_types() {
    let mut stage: StageInfo<SmallLanguage> = StageInfo::default();
    let (qubit, result) = stage.with_builder(|builder| {
        let alloc = qubit::Alloc::new(builder);
        let measure = qubit::Measure::new(builder, squin::Basis::Z, alloc.qubit);
        (alloc.qubit, measure.result)
    });
    let ty = |value: ResultValue| *SSAValue::from(value).expect_info(&stage).ty();
    assert_eq!(
        (ty(qubit), ty(result)),
        (SquinType::Qubit, SquinType::Bool)
    );
}

#[test]
fn the_shape_traits_work_on_the_wrapped_statements() {
    let (qubit, qubit_out) = (SSAValue::from(TestSSAValue(0)), TestSSAValue(1));
    let h = gate::H {
        qubit,
        qubit_out: SSAValue::from(qubit_out).into(),
    };
    assert_eq!(h.threads().len(), 1);
}
