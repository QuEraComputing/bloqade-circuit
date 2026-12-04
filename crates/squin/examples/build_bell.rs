//! Build and verify a Bell circuit with Kirin's generated operation constructors.
//!
//! The kernel body is one graph. The builder makes each statement first and
//! then adds the statements to the graph as its nodes.

use kirin::prelude::*;
use squin::ir::dialects::gate::{Controlled, ControlledName, H};
use squin::ir::dialects::kernel::Kernel;
use squin::ir::dialects::qubit::{Alloc, Free, Measure};
use squin::ir::dialects::tensor::New;
use squin::ir::types::Element;
use std::error::Error;

use squin::SquinStage;
use squin::emit::ppvm;
use squin::{Length, Program, SquinType, verify};

fn main() -> Result<(), Box<dyn Error>> {
    let mut pipeline = Program::new();
    pipeline.parse("stage @kernel fn @main() -> Tensor[MeasurementResult; 2];")?;
    let stage = pipeline.stage_by_name("kernel").expect("The stage exists.");
    let function = pipeline.resolve_staged_function("main", stage).unwrap();

    pipeline
        .stage_mut(stage)
        .and_then(SquinStage::squin_mut)
        .unwrap()
        .with_builder(|builder| {
            // The operation declarations supply the Wire and MeasurementResult result types.
            let a = Alloc::new(builder);
            let b = Alloc::new(builder);
            let h = H::new(builder, a.wire);
            let cx = Controlled::new(builder, ControlledName::CX, h.wire_out, b.wire);
            let left = Measure::new(builder, cx.control_out);
            let right = Measure::new(builder, cx.target_out);
            let free_left = Free::new(builder, left.wire_out);
            let free_right = Free::new(builder, right.wire_out);
            let results = vec![left.result.into(), right.result.into()];
            let (packed, bits) = New::build(builder, results, Element::MeasurementResult);
            let nodes = [
                a.id,
                b.id,
                h.id,
                cx.id,
                left.id,
                right.id,
                free_left.id,
                free_right.id,
                packed,
            ];
            let mut graph = builder.digraph().name("main");
            for node in nodes {
                graph = graph.node(node);
            }
            let body = graph.yield_value(bits.into()).new();
            let signature = Signature::new(
                Vec::new(),
                SquinType::tensor(Element::MeasurementResult, Length::Known(2)),
                (),
            );
            let definition = Kernel::new(builder, body, signature);
            builder
                .specialize()
                .staged_func(function)
                .definition(definition)
                .new()
                .unwrap();
        });

    if let Err(violations) = verify(pipeline.stage(stage).and_then(SquinStage::squin).unwrap()) {
        return Err(format!("{violations:?}").into());
    }
    println!("The builders produced:\n{}", pipeline.sprint());
    let program = ppvm::emit(&pipeline, "kernel", "main")?;
    println!("ppvm program:\n{program}");
    Ok(())
}
