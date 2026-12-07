mod common;

use kirin::prelude::*;

const GRID: &str = include_str!("kernels/grid_pair.kirin");

#[test]
fn coordinates_survive_printing_and_select_the_correct_wires() {
    let program = common::check(GRID).unwrap();
    let text = program.sprint();
    assert!(text.contains("[(%zero, %two), (%one, %zero)]"), "{text}");
    assert_eq!(common::check(&text).unwrap().sprint(), text);
    let measures: String = (0..6).map(|q| format!("measure {q}\n")).collect();
    assert_eq!(
        common::gates(&program),
        format!("h 2\ncnot 2 3\n{measures}")
    );
}

#[test]
fn the_verifier_rejects_axis_overflow_and_duplicate_cells() {
    for (from, to, expected) in [
        ("constant 2 ->", "constant 3 ->", "axis 1 of length 3"),
        ("constant 1 ->", "constant -1 ->", "axis 0 of length 2"),
        ("(%one, %zero)", "(%zero, %two)", "distinct cells"),
        (
            "} -> Tensor[Wire; 2, 3]",
            "} -> Tensor[Wire; 3, 2]",
            "shape",
        ),
    ] {
        let Err(common::Rejected::Invalid(issues)) = common::check(&GRID.replace(from, to)) else {
            panic!("The verifier must reject the coordinates.");
        };
        assert!(
            issues
                .iter()
                .any(|issue| issue.to_string().contains(expected)),
            "{issues:?}"
        );
    }
    let invalid = GRID.replace(
        "(%zero, %two), (%one, %zero)",
        "(%zero), (%two, %one, %zero)",
    );
    assert!(matches!(
        common::check(&invalid),
        Err(common::Rejected::Parse(_))
    ));
}

#[test]
fn two_wire_cells_need_constant_coordinates() {
    let text = GRID
        .replace(
            "%one = constant 1 -> Int;",
            "%one = sub %zero, %zero -> Int;",
        )
        .replace("(%one, %zero)", "(%one, %two)");
    let Err(common::Rejected::Invalid(issues)) = common::check(&text) else {
        panic!("The verifier must reject a computed coordinate in a two-cell update.");
    };
    assert!(
        issues
            .iter()
            .any(|issue| issue.to_string().contains("constant coordinates")),
        "{issues:?}"
    );
}

#[cfg(feature = "ppvm")]
#[test]
fn ppvm_entangles_the_two_selected_cells() {
    use ppvm_vihaco::measurements::MeasurementOutcome::Zero;
    let result = common::ppvm::run(&common::check(GRID).unwrap());
    assert_eq!(result.len(), 6);
    assert_eq!(result[2], result[3]);
    assert_eq!([result[0], result[1], result[4], result[5]], [Zero; 4]);
}
