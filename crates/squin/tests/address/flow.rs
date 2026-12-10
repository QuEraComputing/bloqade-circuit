//! Check the facts that the analysis finds through `if` statements, loops and classical values.

use super::*;

#[test]
fn an_if_with_an_unknown_condition_keeps_a_qubit_that_both_arms_yield() {
    let pipeline = program(
        "%c: Bool",
        "%a0 = alloc;
         %a1 = if %c (%a0) then digraph ^then(%t: Qubit) {
           %flipped = x %t;
           yield %flipped;
         } else digraph ^else(%e: Qubit) {
           yield %e;
         } -> Qubit;
         free %a1;
         %n = constant 0 -> Int;",
    );
    let addresses = address::analyze(&pipeline, "kernel", "main").unwrap();
    let [a0, a1] = facts(&pipeline, &addresses, &["%a0", "%a1"])
        .try_into()
        .unwrap();
    assert_eq!(qubit(&a0), qubit(&a1));
}

#[test]
fn a_cell_at_a_loop_index_has_no_fixed_qubit() {
    let pipeline = program(
        "",
        "%n = constant 0 -> Int;
         %end = constant 3 -> u64;
         %zero = constant 0 -> u64;
         %one = constant 1 -> u64;
         %r0 = alloc_register(3) -> Array[Qubit; 3];
         %r3 = for %zero..%end step %one (%r0) do digraph ^body(%k: u64, %r: Array[Qubit; 3]) {
           %r2_hole, %a0 = array.take(%r, %k):Array[Qubit; 3] -> Array[Qubit; 3], Qubit;
           %a1 = h %a0;
           %r2 = array.set(%r2_hole, %k, %a1):Array[Qubit; 3] -> Array[Qubit; 3];
           yield %r2;
         } -> Array[Qubit; 3];
         free_register %r3;",
    );
    let addresses = address::analyze(&pipeline, "kernel", "main").unwrap();
    let [r0, a1, r3] = facts(&pipeline, &addresses, &["%r0", "%a1", "%r3"])
        .try_into()
        .unwrap();
    assert_eq!(a1, Address::Top);
    assert_eq!(
        r3, r0,
        "a one-cell update that yields its own qubit leaves the register unchanged"
    );
}

#[test]
fn a_function_with_two_specializations_is_an_error() {
    let text = "stage @kernel fn @main(Any) -> Int;
        specialize @kernel fn @main(Int) -> Int digraph ^main(%x: Int) { yield %x; }
        specialize @kernel fn @main(Any) -> Int digraph ^main(%x: Any) {
          %n = constant 0 -> Int;
          yield %n;
        }";
    let mut pipeline = Program::new();
    pipeline.parse(text).expect("the program parses");
    let error = address::analyze(&pipeline, "kernel", "main")
        .err()
        .expect("two bodies");
    assert!(
        matches!(
            error,
            address::AddressError::Specializations { count: 2, .. }
        ),
        "{error}"
    );
}

#[test]
fn known_truth_values_stay_known_through_bitwise_statements() {
    let pipeline = program(
        "",
        "%t = constant true -> Bool;
         %f = constant false -> Bool;
         %x = xor %t, %f -> Bool;
         %y = and %x, %f -> Bool;
         %z = not %y -> Bool;
         %n = constant 6 -> Int;
         %two = constant 2 -> Int;
         %m = shr %n, %two -> Int;",
    );
    let addresses = address::analyze(&pipeline, "kernel", "main").unwrap();
    let found = facts(&pipeline, &addresses, &["%x", "%y", "%z", "%m"]);
    assert_eq!(
        found,
        [
            Address::Bool(true),
            Address::Bool(false),
            Address::Bool(true),
            Address::Int(1)
        ]
    );
}
