//! Define the context that a type rule reads types from and reports to.

use kirin::prelude::*;

use crate::ir::types::{Element, Shape, SquinType, TensorType};

/// Give a type rule the types of the program and collect its findings.
///
/// The verifier implements this trait. A statement uses the provided methods,
/// which build on the required ones.
pub trait TypeCheck {
    /// Return the value of `value` if an integer constant defines it.
    fn integer_constant(&self, _value: SSAValue) -> Option<i64> {
        None
    }

    /// Return the type of `value`.
    fn ty(&self, value: SSAValue) -> SquinType;

    /// Return the ports of the graph `graph`, in order.
    fn ports(&self, graph: DiGraph) -> Vec<SSAValue>;

    /// Return the values that the graph `graph` yields, in order.
    fn graph_yields(&self, graph: DiGraph) -> Vec<SSAValue>;

    /// Return the number of edge ports of the graph `graph`, which come before its captures.
    fn edge_port_count(&self, graph: DiGraph) -> usize;

    /// Record that `value` has another type than the type `expected` names.
    fn report_type(&mut self, value: SSAValue, expected: String);

    /// Record that a statement passes `found` values where `expected` must arrive.
    fn report_arity(&mut self, expected: usize, found: usize);

    /// Record that a loop has `results` results and its graph carries `carried` edge ports.
    fn report_carried(&mut self, carried: usize, results: usize);

    /// Record that `value` has another type than the type `expected` names.
    fn fail(&mut self, value: impl Into<SSAValue>, expected: impl Into<String>) {
        self.report_type(value.into(), expected.into());
    }

    /// Return whether `found` equals `expected`, and record a violation if it does not.
    fn arity(&mut self, expected: usize, found: usize) -> bool {
        if expected != found {
            self.report_arity(expected, found);
        }
        expected == found
    }

    /// Return whether the loop graph `body` carries one edge port for each of `results`, and record a violation if it does not.
    ///
    /// `leading` counts the edge ports before the carried ones, such as the
    /// index of a `for`. An edge port after them would receive the same
    /// input on every run, so a wire there would have one use for each run.
    fn carries(&mut self, body: DiGraph, leading: usize, results: usize) -> bool {
        let carried = self.edge_port_count(body).saturating_sub(leading);
        if carried != results {
            self.report_carried(carried, results);
        }
        carried == results
    }

    /// Require `value` to fit `expected` and keep its ownership rule.
    fn expect(&mut self, value: impl Into<SSAValue>, expected: SquinType) {
        let value = value.into();
        if !fits(self.ty(value), expected) {
            self.fail(value, expected.to_string());
        }
    }

    /// Require each value to fit `expected` and keep its ownership rule.
    fn each<V: Into<SSAValue>>(
        &mut self,
        values: impl IntoIterator<Item = V>,
        expected: SquinType,
    ) {
        for value in values {
            self.expect(value, expected);
        }
    }

    /// Require the type of `value` to be exactly `expected`.
    fn exact(&mut self, value: impl Into<SSAValue>, expected: SquinType) {
        let value = value.into();
        if self.ty(value) != expected {
            self.fail(value, expected.to_string());
        }
    }

    /// Require `computed` to fit the declared type of `value` and keep its ownership rule.
    fn covers(&mut self, value: impl Into<SSAValue>, computed: SquinType) {
        let value = value.into();
        if !fits(computed, self.ty(value)) {
            self.fail(value, computed.to_string());
        }
    }

    /// Require `value` to be a register with every element in place.
    fn whole(&mut self, value: impl Into<SSAValue>) {
        let value = value.into();
        if let Some((_, lent)) = self.register(value)
            && lent != 0
        {
            self.fail(value, "a wire tensor with all its elements in place");
        }
    }

    /// Return the length and the lent count of `value` if it is a register.
    fn register(&mut self, value: impl Into<SSAValue>) -> Option<(Shape, u32)> {
        let value = value.into();
        match self.ty(value) {
            SquinType::Tensor(TensorType {
                element: Element::Wire,
                shape,
                lent,
            }) => Some((shape, lent)),
            _ => {
                self.fail(value, "a register");
                None
            }
        }
    }

    /// Require each value of `sources` to fit the type of its `targets` value.
    fn flows<S, T>(&mut self, sources: &[S], targets: &[T])
    where
        S: Copy + Into<SSAValue>,
        T: Copy + Into<SSAValue>,
    {
        if !self.arity(targets.len(), sources.len()) {
            return;
        }
        for (source, target) in sources.iter().zip(targets) {
            let expected = self.ty((*target).into());
            self.expect(*source, expected);
        }
    }

    /// Check the ports and the yield of the kernel graph `body` against its signature.
    fn kernel(&mut self, body: DiGraph, signature: &Signature<SquinType>) {
        let ports = self.ports(body);
        if self.arity(signature.params().len(), ports.len()) {
            for (port, expected) in ports.iter().zip(signature.params()) {
                self.exact(*port, *expected);
            }
        }
        let returned = self.graph_yields(body);
        let expected = signature.ret().returns();
        if self.arity(expected.len(), returned.len()) {
            for (value, ty) in returned.iter().zip(expected) {
                self.expect(*value, ty);
            }
        }
    }
}

/// Check whether execution can pass a value from `source` to `target`.
pub(super) fn fits(source: SquinType, target: SquinType) -> bool {
    // Bottom describes a value that execution cannot produce.
    // The evaluator copies non-linear values, so a type change must preserve the ownership rule.
    source != SquinType::Bottom
        && source.is_linear() == target.is_linear()
        && source.is_subseteq(&target)
}
