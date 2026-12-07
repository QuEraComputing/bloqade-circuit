//! Make the address facts a flat lattice for Kirin's forward engine.

use kirin::prelude::{HasBottom, HasTop, Lattice, Widen};

use super::Address;

impl Lattice for Address {
    fn join(&self, other: &Self) -> Self {
        match (self, other) {
            (Address::Bottom, fact) | (fact, Address::Bottom) => fact.clone(),
            (left, right) if left == right => left.clone(),
            _ => Address::Top,
        }
    }

    fn meet(&self, other: &Self) -> Self {
        match (self, other) {
            (Address::Top, fact) | (fact, Address::Top) => fact.clone(),
            (left, right) if left == right => left.clone(),
            _ => Address::Bottom,
        }
    }

    fn is_subseteq(&self, other: &Self) -> bool {
        self.join(other) == *other
    }
}

impl HasBottom for Address {
    fn bottom() -> Self {
        Address::Bottom
    }
}

impl HasTop for Address {
    fn top() -> Self {
        Address::Top
    }
}

/// Widen by joining, because the flat lattice has a finite height.
impl Widen for Address {
    fn widen(&self, other: &Self) -> Self {
        self.join(other)
    }
}
