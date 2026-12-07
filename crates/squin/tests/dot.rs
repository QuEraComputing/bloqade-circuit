//! Check the Graphviz pictures of the simple view and the full view.

mod common;

use squin::emit::dot::{View, emit};

const LOOP: &str = "%n = constant 3 -> Int;
    %zero = constant 0 -> Int;
    %one = constant 1 -> Int;
    %r0 = alloc_register %n -> Tensor[Wire; 3];
    %r3 = for %zero..%n step %one (%r0) do digraph ^body(%i: Int, %r: Tensor[Wire; 3]) {
      %r2 = tensor.update %r [(%i)] do digraph ^cell(%a0: Wire) {
        %a1 = h %a0;
        yield %a1;
      } -> Tensor[Wire; 3];
      yield %r2;
    } -> Tensor[Wire; 3];
    free_register %r3;
    yield %n;";

/// Put a gate on each element of a register, with a constant index for each update.
const ELEMENTS: &str = "%n = constant 3 -> Int;
    %r0 = alloc_register %n -> Tensor[Wire; 3];
    %i0 = constant 0 -> Int;
    %r1 = tensor.update %r0 [(%i0)] do digraph ^first(%a0: Wire) {
      %a1 = h %a0;
      yield %a1;
    } -> Tensor[Wire; 3];
    %i1 = constant 1 -> Int;
    %r2 = tensor.update %r1 [(%i1)] do digraph ^second(%b0: Wire) {
      %b1 = h %b0;
      yield %b1;
    } -> Tensor[Wire; 3];
    %i2 = constant 2 -> Int;
    %r3 = tensor.update %r2 [(%i2)] do digraph ^third(%c0: Wire) {
      %c1 = h %c0;
      yield %c1;
    } -> Tensor[Wire; 3];
    free_register %r3;
    yield %n;";

const REPEAT: &str = "%theta = constant 0.25 -> Float;
    %d0 = alloc;
    %d1, %t1 = while (%d0, %theta) do digraph ^inject(%d: Wire, %t: Float) {
      %a0 = alloc;
      %a1 = rz(%t) %a0;
      %d2, %a2 = cx %d, %a1;
      %a3, %m = measure %a2;
      free %a3;
      %done = is_zero %m;
      %two = constant 2.0 -> Float;
      %t2 = mul %t, %two -> Float;
      yield %done, %d2, %t2;
    } -> Wire, Float;
    free %d1;
    %n = constant 0 -> Int;
    yield %n;";

fn draw(body: &str, view: View) -> String {
    emit(&common::kernel("", body), "kernel", "main", view).unwrap()
}

/// Return the Graphviz name of each node whose label is `label`.
fn nodes_labeled(text: &str, label: &str) -> Vec<String> {
    let pattern = format!(" [label=\"{label}\"");
    let lines = text.lines().filter(|line| line.contains(&pattern));
    lines
        .map(|line| line.trim().split(' ').next().unwrap().to_string())
        .collect()
}

#[test]
fn the_simple_view_names_the_loop_and_the_updated_element() {
    let text = draw(LOOP, View::Simple);
    assert!(text.contains("label=\"for i in 0..3\";"), "{text}");
    assert_eq!(nodes_labeled(&text, "h r[i]").len(), 1, "{text}");
    assert!(!text.contains("tensor.update"), "{text}");
}

#[test]
fn the_full_view_draws_every_statement_and_port() {
    let text = draw(LOOP, View::Full);
    assert!(text.contains("label=\"tensor.update [(%i)]\";"), "{text}");
    for label in ["h", "constant 3"] {
        assert_eq!(nodes_labeled(&text, label).len(), 1, "{label}\n{text}");
    }
    assert!(text.contains("%r: Tensor[Wire; 3]"), "{text}");
    assert!(text.contains("label=\"%a0\""), "{text}");
}

#[test]
fn the_simple_view_of_a_while_names_its_stop_flag_and_its_carried_angle() {
    let text = draw(REPEAT, View::Simple);
    assert!(text.contains("label=\"repeat until m = 0\";"), "{text}");
    assert_eq!(nodes_labeled(&text, "rz(t)").len(), 1, "{text}");
}

#[test]
fn the_gates_on_different_elements_share_no_edge() {
    let text = draw(ELEMENTS, View::Simple);
    let gates: Vec<String> = (0..3)
        .flat_map(|k| nodes_labeled(&text, &format!("h r[{k}]")))
        .collect();
    assert_eq!(gates.len(), 3, "{text}");
    for from in &gates {
        for to in &gates {
            assert!(
                !text.contains(&format!("{from} -> {to} ")),
                "{from} -> {to}\n{text}"
            );
        }
    }
}

#[test]
fn the_emitter_draws_a_program_that_breaks_a_rule() {
    let body = "%q0 = alloc;
                %q1 = h %q0;
                %q2 = x %q0;
                free %q1;
                free %q2;
                %n = constant 0 -> Int;
                yield %n;";
    let text = draw(body, View::Simple);
    let alloc = nodes_labeled(&text, "alloc");
    assert_eq!(alloc.len(), 1, "{text}");
    assert_eq!(
        text.matches(&format!("{} -> ", alloc[0])).count(),
        2,
        "{text}"
    );
}
