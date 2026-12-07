//! Check the type rules of classical statements and of kernel signatures.

use super::*;

#[test]
fn a_sum_of_an_integer_and_a_float_fails() {
    let body = "%n = constant 1 -> Int;
                %sum = add %n, %x -> Int;
                yield %sum;";
    assert_eq!(rules("%x: Float", body), [Rule::Type]);
}

#[test]
fn a_comparison_with_an_integer_result_fails() {
    let body = "%n = constant 1 -> Int;
                %less = lt %n, %n -> Int;
                yield %n;";
    assert_eq!(rules("", body), [Rule::Type]);
}

#[test]
fn a_function_cannot_return_a_wire_as_an_integer() {
    assert_eq!(rules("", "%a = alloc; yield %a;"), [Rule::Type]);
}

#[test]
fn a_function_must_return_the_declared_number_of_values() {
    for body in ["yield;", "%n = constant 0 -> Int; yield %n, %n;"] {
        assert_eq!(rules("", body), [Rule::Type], "{body}");
    }
}

#[test]
fn a_kernel_graph_must_match_its_declared_parameters() {
    let text = "stage @kernel fn @main(Float) -> Int;
                specialize @kernel fn @main(Float) -> Int digraph ^main(%n: Int) {
                  yield %n;
                }";
    let found = text_violations(text);
    assert_eq!(
        found.iter().map(Violation::rule).collect::<Vec<_>>(),
        [Rule::Type]
    );
}

#[test]
fn each_read_of_a_measurement_result_gives_a_bool() {
    let body = "                %a0 = alloc;
                %a1, %m = measure %a0;
                %zero = is_zero %m;
                %one = is_one %m;
                %lost = is_lost %m;
                %either = or %zero, %one -> Bool;
                %kept = not %lost -> Bool;
                %sure = and %either, %kept -> Bool;
                free %a1;
                %n = constant 0 -> Int;
                yield %n;";
    assert_eq!(violations("", body), []);
}

#[test]
fn a_bitwise_statement_on_mixed_types_fails() {
    let body = "%t = constant true -> Bool;
                %n = constant 0 -> Int;
                %x = and %t, %n -> Bool;
                yield %n;";
    assert_eq!(rules("", body), [Rule::Type]);
}
