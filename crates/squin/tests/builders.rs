//! Check generated result types and the verifier boundary for Rust-built programs.

mod common;

use kirin::prelude::*;
use kirin_arith::ArithType;
use kirin_constant::Constant;
use squin::SquinStage;
use squin::ir::dialects::gate::*;
use squin::ir::dialects::kernel::Kernel;
use squin::ir::dialects::qubit::{Alloc, Free, Measure, Reset};
use squin::ir::dialects::register::{FreeRegister, Pack};
use squin::ir::dialects::tensor::{Get, Len, New};
use squin::ir::types::Element;
use squin::{Length, Program, Rule, Scalar, Squin, SquinType, verify};

/// Build a kernel that applies every gate once, with `angle` as the angle of each rotation.
fn gate_program(angle: Scalar) -> Program {
    let mut pipeline = Program::new();
    pipeline.parse("stage @kernel fn @main() -> Int;").unwrap();
    let stage = pipeline.stage_by_name("kernel").unwrap();
    let function = pipeline.resolve_staged_function("main", stage).unwrap();
    pipeline
        .stage_mut(stage)
        .and_then(SquinStage::squin_mut)
        .unwrap()
        .with_builder(|builder| {
            let angle = Constant::<Scalar, SquinType>::new(builder, angle);
            let zero = Constant::<Scalar, SquinType>::new(builder, Scalar::from(0_i64));
            let left = Alloc::new(builder);
            let right = Alloc::new(builder);
            let mut statements = vec![angle.id, zero.id, left.id, right.id];
            let (mut a, mut b) = (left.wire, right.wire);

            for name in [PauliName::X, PauliName::Y, PauliName::Z] {
                let next = Pauli::new(builder, name, a);
                statements.push(next.id);
                a = next.wire_out;
            }
            let hadamard = H::new(builder, a);
            statements.push(hadamard.id);
            a = hadamard.wire_out;
            let roots = [
                RootName::S,
                RootName::SDag,
                RootName::T,
                RootName::TDag,
                RootName::SqrtX,
                RootName::SqrtXDag,
                RootName::SqrtY,
                RootName::SqrtYDag,
            ];
            for name in roots {
                let next = Root::new(builder, name, a);
                statements.push(next.id);
                a = next.wire_out;
            }
            for name in [RotationName::Rx, RotationName::Ry, RotationName::Rz] {
                let next = Rotation::new(builder, name, angle.result, a);
                statements.push(next.id);
                a = next.wire_out;
            }
            let general = U3::new(builder, angle.result, angle.result, angle.result, a);
            statements.push(general.id);
            a = general.wire_out;
            for name in [ControlledName::CX, ControlledName::CY, ControlledName::CZ] {
                let next = Controlled::new(builder, name, a, b);
                statements.push(next.id);
                (a, b) = (next.control_out, next.target_out);
            }
            let reset = Reset::new(builder, a);
            let measure = Measure::new(builder, reset.wire_out);
            let bits = New::build(
                builder,
                vec![measure.result.into()],
                Element::MeasurementResult,
            );
            let bit = Get::new(builder, bits.1, zero.result);
            builder.ssa_arena_mut()[SSAValue::from(bit.element)]
                .set_ty(SquinType::MeasurementResult);
            let length = Len::new(builder, bits.1);
            let register = Pack::new(builder, vec![measure.wire_out.into(), b.into()]);
            let free = FreeRegister::new(builder, register.register);
            statements.extend([
                reset.id,
                measure.id,
                bits.0,
                bit.id,
                length.id,
                register.id,
                free.id,
            ]);
            let mut graph = builder.digraph().name("main");
            for statement in statements {
                graph = graph.node(statement);
            }
            let body = graph.yield_value(length.length.into()).new();
            let signature = Signature::new(Vec::new(), SquinType::Number(ArithType::I64), ());
            let definition = Kernel::new(builder, body, signature);
            builder
                .specialize()
                .staged_func(function)
                .definition(definition)
                .new()
                .unwrap();
        });
    pipeline
}

#[test]
fn generated_gate_builders_and_packing_give_the_result_types() {
    let pipeline = gate_program(Scalar::from(0.25));
    let stage = pipeline.stage_by_name("kernel").unwrap();
    let verified = verify(pipeline.stage(stage).and_then(SquinStage::squin).unwrap());
    assert!(verified.is_ok(), "{verified:?}");
    let text = pipeline.sprint();
    assert!(!text.contains("Any"), "{text}");
    assert!(text.contains("Tensor[MeasurementResult; 1]"), "{text}");
    assert!(text.contains("Tensor[Wire; 2]"), "{text}");
}

#[test]
fn generated_result_types_preserve_operand_type_checks() {
    let pipeline = gate_program(Scalar::from(1_i64));
    let stage = pipeline.stage_by_name("kernel").unwrap();
    let violations = verify(pipeline.stage(stage).and_then(SquinStage::squin).unwrap())
        .err()
        .unwrap();
    assert!(
        violations
            .iter()
            .any(|violation| violation.rule() == Rule::Type)
    );
}

#[test]
fn a_written_type_on_a_fixed_quantum_result_is_a_parse_error() {
    // The operation fixes these result types, so the text format has no place for them.
    for body in [
        "%a = alloc -> Int; free %a;",
        "%a = alloc; %b = h %a -> Int; free %b;",
        "%a = alloc; %b = reset %a -> Int; free %b;",
        "%a = alloc; %b, %bit = measure %a -> Wire, Int; free %b;",
    ] {
        let text = format!(
            "stage @kernel fn @main() -> Int;
             specialize @kernel fn @main() -> Int digraph ^main() {{
               {body} %zero = constant 0 -> Int; yield %zero;
             }}"
        );
        let result = common::check(&text);
        assert!(matches!(result, Err(common::Rejected::Parse(_))), "{text}");
    }
}

#[test]
fn empty_packs_have_known_zero_length() {
    let mut builder = BuilderStageInfo::<Squin>::default();
    let (_, bits) = New::build(&mut builder, Vec::new(), Element::MeasurementResult);
    let register = Pack::new(&mut builder, Vec::new());
    let stage = builder.finalize().unwrap();
    assert_eq!(
        *bits.expect_info(&stage).ty(),
        SquinType::tensor(Element::MeasurementResult, Length::Known(0))
    );
    assert_eq!(
        *register.register.expect_info(&stage).ty(),
        SquinType::register(Length::Known(0))
    );
}

#[test]
fn gate_projection_uses_kirins_nested_wrapper_support() {
    let mut builder = BuilderStageInfo::<Squin>::default();
    let allocated = Alloc::new(&mut builder);
    let h = H::new(&mut builder, allocated.wire);
    let free = Free::new(&mut builder, h.wire_out);
    builder
        .digraph()
        .node(allocated.id)
        .node(h.id)
        .node(free.id)
        .new();
    let stage = builder.finalize().unwrap();
    let definition = h.id.definition(&stage).clone();
    let projected: H = definition.try_project_to().unwrap();
    assert_eq!(projected.wire_out, h.wire_out);
}
