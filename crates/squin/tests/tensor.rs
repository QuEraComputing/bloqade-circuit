mod common;

use Length::{Any, Known};
use kirin::parsers::parse_ast;
use kirin::prelude::*;
use squin::{Element, Length, Rule, Shape, SquinType};

const GRID: &str = include_str!("kernels/tensor.kirin");

#[test]
fn the_shape_determines_offsets_and_the_element_determines_ownership() {
    let shape = Shape::new(&[Known(2), Known(3), Known(4)]).unwrap();
    assert_eq!(shape.offset(&[1, 2, 3]), Some(23));
    assert_eq!(shape.offset(&[1, 3, 0]), None);
    assert_eq!(shape.offset(&[1, 2]), None);
    assert_eq!(shape.checked_index(&[0, -1, 1]), Some(24));
    for element in [Element::MeasurementResult, Element::Bool, Element::Wire] {
        let ty = SquinType::tensor(element, shape);
        assert_eq!(parse_ast::<SquinType>(&ty.to_string()).unwrap(), ty);
        assert_eq!(ty.is_linear(), element.ty().is_linear());
    }
    let register = parse_ast::<SquinType>("Tensor[Wire; ?; lent=1]").unwrap();
    assert_eq!(
        register,
        parse_ast::<SquinType>("Tensor[Wire; ?; lent=1]").unwrap()
    );
    assert!(parse_ast::<SquinType>("Tensor[Bool; 2, 3; lent=1]").is_err());
    assert!(Shape::new(&[Known(u64::MAX), Known(2)]).is_err());
    let empty = Shape::new(&[Known(u64::MAX), Known(u64::MAX), Known(0)]).unwrap();
    assert_eq!(empty.offset(&[1, 1, 0]), None);
}

#[test]
fn matching_shapes_compare_each_axis() {
    let make = |dims: &[Length]| SquinType::tensor(Element::Bool, Shape::new(dims).unwrap());
    let a = make(&[Known(2), Known(3)]);
    let b = make(&[Known(2), Known(4)]);
    let wide = make(&[Known(2), Any]);
    assert_eq!(a.join(&b), wide);
    assert_eq!(wide.meet(&a), a);
    assert_eq!(a.meet(&b), SquinType::Bottom);
    assert!(!a.is_subseteq(&make(&[Known(3), Known(2)])));
    assert!(!a.is_subseteq(&make(&[Known(6)])));
}

#[test]
fn the_wire_grid_keeps_its_layout_in_ppvm() {
    let program = common::check(GRID).unwrap();
    let text = program.sprint();
    assert_eq!(common::check(&text).unwrap().sprint(), text);
    let measures: String = (0..6).map(|q| format!("measure {q}\n")).collect();
    assert_eq!(common::gates(&program), format!("x 3\n{measures}"));
}

#[test]
fn the_verifier_checks_wire_access_and_measurement_shape() {
    let invalid = [
        GRID.replace("constant 6 ->", "constant 5 ->"),
        GRID.replace("} -> Tensor[Wire; 2, 3];", "} -> Tensor[Wire; 3, 2];"),
        GRID.replace(
            "%ready = tensor.update",
            "%index = tensor.offset (2, 3) (%col);\n%ready = tensor.update",
        ),
        GRID.replace(
            "%ready = tensor.update",
            "%copy = tensor.get %grid, %col -> Wire; free %copy;\n%ready = tensor.update",
        ),
        GRID.replace(
            "Tensor[MeasurementResult; 2, 3]",
            "Tensor[MeasurementResult; 3, 2]",
        ),
    ];
    for text in invalid {
        let Err(common::Rejected::Invalid(issues)) = common::check(&text) else {
            panic!("The tensor kernel must fail verification.");
        };
        assert!(issues.iter().any(|issue| issue.rule() == Rule::Type));
    }
}

#[cfg(feature = "ppvm")]
#[test]
fn ppvm_flips_only_the_first_wire_in_the_second_row() {
    use ppvm_vihaco::measurements::MeasurementOutcome::{One, Zero};
    let program = common::check(GRID).unwrap();
    assert_eq!(
        common::ppvm::run(&program),
        [Zero, Zero, Zero, One, Zero, Zero]
    );
}

#[cfg(feature = "serde")]
#[test]
fn tensor_json_preserves_grid_shapes() {
    let program = common::check(GRID).unwrap();
    let json = serde_json::to_string(&program).unwrap();
    let restored: squin::Program = serde_json::from_str(&json).unwrap();
    assert_eq!(restored.sprint(), program.sprint());
}

#[cfg(feature = "ppvm")]
#[test]
fn classical_tensors_copy_elements_and_preserve_the_original() {
    use ppvm_vihaco::measurements::MeasurementOutcome::One;
    let program = common::kernel(
        "",
        "
        %off = constant false -> Bool;
        %on = constant true -> Bool;
        %one = constant 1 -> Int;
        %zero = constant 0 -> Int;
        %grid = tensor.new %off, %off, %off, %off -> Tensor[Bool; 2, 2];
        %at = tensor.offset (2, 2) (%one, %zero);
        %new = tensor.set %grid, %at, %on -> Tensor[Bool; 2, 2];
        %new_bit = tensor.get %new, %at -> Bool;
        %old_bit = tensor.get %grid, %at -> Bool;
        %changed = xor %new_bit, %old_bit -> Bool;
        %q = alloc;
        %out = if %changed (%q) then digraph ^yes(%a: Wire) {
            %x = x %a; yield %x;
        } else digraph ^no(%b: Wire) { yield %b; } -> Wire;
        %wire, %m = measure %out;
        free %wire; yield %zero;",
    );
    assert_eq!(common::ppvm::run(&program), [One]);
}

#[cfg(feature = "ppvm")]
#[test]
fn runtime_coordinates_use_the_same_row_major_offsets() {
    use ppvm_vihaco::measurements::MeasurementOutcome::{One, Zero};
    let main = GRID.replace(
        "%row = constant 1 -> Int;",
        "
        %anc = alloc;
        %after, %bit = measure %anc;
        free %after;
        %condition = is_zero %bit;
        %row = if %condition () then digraph ^yes() {
            %one = constant 1 -> Int; yield %one;
        } else digraph ^no() { %zero = constant 0 -> Int; yield %zero; } -> Int;",
    );
    let program = common::check(&main).unwrap();
    assert_eq!(
        common::ppvm::run(&program),
        [Zero, Zero, Zero, Zero, One, Zero, Zero]
    );
}

#[test]
fn the_generic_builder_packs_wires_and_preserves_the_shape() {
    use squin::Squin;
    use squin::ir::dialects::{qubit::Alloc, register::RegisterOp, tensor::New};
    let shape = Shape::new(&[Known(1), Known(2)]).unwrap();
    let mut builder = BuilderStageInfo::<Squin>::default();
    assert!(New::build_shaped(&mut builder, vec![], Element::Bool, shape).is_err());
    let wires = (0..2)
        .map(|_| Alloc::new(&mut builder).wire.into())
        .collect();
    let (op, result) = New::build_shaped(&mut builder, wires, Element::Wire, shape).unwrap();
    let stage = builder.finalize().unwrap();
    assert!(matches!(
        op.definition(&stage),
        Squin::Register(RegisterOp::Pack(_))
    ));
    assert_eq!(
        result.expect_info(&stage).ty(),
        &SquinType::tensor(Element::Wire, shape)
    );
}
