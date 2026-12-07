//! Check the noise channels in the parser, the verifier, the noise pass and ppvm.

mod common;

use kirin::prelude::*;
use squin::rewrite::passes::{self, NoiseModel};
use squin::{Rule, SquinStage, verify};

const CHANNELS: &str = "%p = constant 0.01 -> Float; %z = constant 0.0 -> Float;
    %a = alloc; %b = alloc;
    %a1 = depolarize(%p) %a;
    %a2, %b1 = depolarize2(%p) %a1, %b;
    %a3 = pauli_channel(%p, %z, %z) %a2;
    %b2 = qubit_loss(%p) %b1;
    free %a3; free %b2;
    %n = constant 0 -> Int; yield %n;";

#[test]
fn the_channels_print_and_parse_back() {
    let printed = common::kernel("", CHANNELS).sprint();
    for line in [
        "%a1 = depolarize (%p) %a;",
        "%a2, %b1 = depolarize2 (%p) %a1, %b;",
        "%a3 = pauli_channel (%p, %z, %z) %a2;",
        "%b2 = qubit_loss (%p) %b1;",
    ] {
        assert!(printed.contains(line), "{line}\n{printed}");
    }
    let reparsed = common::check(&printed).unwrap_or_else(|error| panic!("{error:?}"));
    assert_eq!(reparsed.sprint(), printed);
}

#[test]
fn a_probability_must_be_a_float() {
    let body = CHANNELS.replace("%p = constant 0.01 -> Float;", "%p = constant 1 -> Int;");
    let Err(common::Rejected::Invalid(found)) = common::check(&common_text(&body)) else {
        panic!("The verifier must reject an Int probability.");
    };
    assert!(
        found.iter().all(|violation| violation.rule() == Rule::Type),
        "{found:?}"
    );
}

/// Wrap `body` in the text of the one function `@main`.
fn common_text(body: &str) -> String {
    format!(
        "stage @kernel fn @main() -> Int;
         specialize @kernel fn @main() -> Int digraph ^main() {{ {body} }}"
    )
}

#[test]
fn the_noise_pass_adds_one_channel_after_each_gate() {
    let mut program = common::check(include_str!("../examples/bell.kirin")).unwrap();
    let stage = program.stage_by_name("kernel").unwrap();
    let model = NoiseModel {
        one_qubit: 0.001,
        two_qubit: 0.01,
    };
    assert_eq!(passes::add_noise(&mut program, stage, model).unwrap(), 4);
    let text = program.sprint();
    assert_eq!(text.matches("= depolarize (").count(), 3, "{text}");
    assert_eq!(text.matches("= depolarize2 (").count(), 1, "{text}");
    verify(program.stage(stage).and_then(SquinStage::squin).unwrap()).unwrap();
    let silent = NoiseModel::default();
    assert_eq!(passes::add_noise(&mut program, stage, silent).unwrap(), 0);
}

#[test]
fn the_emitter_writes_each_channel_as_one_instruction() {
    let written = common::gates(&common::kernel("", CHANNELS));
    let names = ["depolarize 0", "depolarize2 0 1", "paulierror 0", "loss 1"];
    let expected: String = names.iter().map(|line| format!("{line}\n")).collect();
    assert_eq!(written, expected);
}

#[cfg(feature = "ppvm")]
#[test]
fn a_certain_x_error_flips_and_a_certain_loss_loses_the_atom() {
    use ppvm_vihaco::measurements::MeasurementOutcome::{Lost, One};
    let body = "%one = constant 1.0 -> Float; %zero = constant 0.0 -> Float;
        %a = alloc; %b = alloc;
        %a1 = pauli_channel(%one, %zero, %zero) %a;
        %b1 = qubit_loss(%one) %b;
        %a2, %ma = measure %a1; %b2, %mb = measure %b1;
        free %a2; free %b2;
        %n = constant 0 -> Int; yield %n;";
    assert_eq!(common::ppvm::run(&common::kernel("", body)), [One, Lost]);
}

/// Return the 15 probability operands of a two-qubit Pauli channel with `xx` at probability `%one` and the rest at `%zero`.
fn only_xx() -> String {
    let names: Vec<&str> = (0..15)
        .map(|k| if k == 4 { "%one" } else { "%zero" })
        .collect();
    names.join(", ")
}

#[test]
fn the_list_channels_print_and_parse_back() {
    let body = format!(
        "%one = constant 1.0 -> Float; %zero = constant 0.0 -> Float;
        %a = alloc; %b = alloc;
        %a1, %b1 = pauli_channel2({}) %a, %b;
        %a2 = qubit_leakage(%zero, %one) %a1;
        %a3, %b2 = correlated_loss(%one) %a2, %b1 -> Wire, Wire;
        free %a3; free %b2;
        %n = constant 0 -> Int; yield %n;",
        only_xx()
    );
    let printed = common::kernel("", &body).sprint();
    assert!(
        printed.contains("%a2 = qubit_leakage (%zero, %one) %a1;"),
        "{printed}"
    );
    assert!(
        printed.contains("correlated_loss (%one) %a2, %b1 -> Wire, Wire;"),
        "{printed}"
    );
    let reparsed = common::check(&printed).unwrap_or_else(|error| panic!("{error:?}"));
    assert_eq!(reparsed.sprint(), printed);
    let written = common::gates(&common::kernel("", &body));
    let expected = "twoqubitpaulierror 0 1\nleakage 0\ncorrelatedloss 0 1\n";
    assert_eq!(written, expected);
}

#[cfg(feature = "ppvm")]
#[test]
fn a_certain_xx_error_flips_both_and_a_certain_correlated_loss_loses_both() {
    use ppvm_vihaco::measurements::MeasurementOutcome::{Lost, One};
    let measured = "%a8, %ma = measure %a7; %b8, %mb = measure %b7;
        free %a8; free %b8; %n = constant 0 -> Int; yield %n;";
    let start =
        "%one = constant 1.0 -> Float; %zero = constant 0.0 -> Float; %a = alloc; %b = alloc;";
    let flip = format!(
        "{start} %a7, %b7 = pauli_channel2({}) %a, %b; {measured}",
        only_xx()
    );
    assert_eq!(common::ppvm::run(&common::kernel("", &flip)), [One, One]);
    let lose = format!("{start} %a7, %b7 = correlated_loss(%one) %a, %b -> Wire, Wire; {measured}");
    assert_eq!(common::ppvm::run(&common::kernel("", &lose)), [Lost, Lost]);
}

#[cfg(feature = "ppvm")]
#[test]
fn depolarize_flips_a_qubit_in_two_thirds_of_its_errors() {
    use ppvm_vihaco::measurements::MeasurementOutcome::One;
    // Of the three Pauli errors, `x` and `y` flip the zero state and `z` keeps it.
    let body = "%p = constant 0.3 -> Float; %a = alloc;
        %a1 = depolarize(%p) %a;
        %a2, %m = measure %a1; free %a2;
        %n = constant 0 -> Int; yield %n;";
    let program = common::kernel("", body);
    let shots = 2000;
    let flips = (0..shots)
        .filter(|_| common::ppvm::run(&program) == [One])
        .count();
    let rate = flips as f64 / shots as f64;
    assert!((rate - 0.2).abs() < 0.04, "flip rate {rate}");
}
