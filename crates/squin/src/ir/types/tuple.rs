//! Define the tuple type, which names the results of a kernel with more than one result.
//!
//! No value of a squin program has a tuple type. A signature such as
//! `fn @prep(Wire) -> (Wire, MeasurementResult)` says that the kernel graph
//! yields two values, and a call of `@prep` has two results. Each wire stays
//! its own linear value, so the verifier counts its uses as before.

use std::collections::HashSet;
use std::fmt;
use std::sync::{Mutex, OnceLock};

use kirin::prelude::Lattice;

use super::SquinType;

/// Hold the element types of a tuple in order, such as `(Wire, MeasurementResult)`.
///
/// `SquinType` is `Copy`, so a tuple holds a shared slice. `Tuple::new`
/// keeps one slice for each list of element types, and the slice lives until
/// the process ends. A program names few tuple types, so the memory stays small.
#[derive(Clone, Copy, Debug, Hash, PartialEq, Eq)]
pub struct Tuple(&'static [SquinType]);

impl Tuple {
    /// Return the tuple of `elements`, and reuse the slice of an equal tuple.
    pub fn new(elements: Vec<SquinType>) -> Self {
        static TUPLES: OnceLock<Mutex<HashSet<&'static [SquinType]>>> = OnceLock::new();
        let mut tuples = TUPLES
            .get_or_init(Default::default)
            .lock()
            .expect("no thread panics while it holds the tuple table");
        if let Some(found) = tuples.get(elements.as_slice()) {
            return Tuple(found);
        }
        let leaked: &'static [SquinType] = Box::leak(elements.into_boxed_slice());
        tuples.insert(leaked);
        Tuple(leaked)
    }

    /// Return the element types of the tuple, in order.
    pub fn elements(self) -> &'static [SquinType] {
        self.0
    }

    /// Tell whether each element of `self` fits the element of `other` at the same position.
    pub(super) fn is_subseteq(self, other: Tuple) -> bool {
        self.0.len() == other.0.len() && self.0.iter().zip(other.0).all(|(a, b)| a.is_subseteq(b))
    }

    /// Join the elements at each position, or return `None` if the lengths differ.
    pub(super) fn join(self, other: Tuple) -> Option<Tuple> {
        let same = self.0.len() == other.0.len();
        same.then(|| Tuple::new(self.0.iter().zip(other.0).map(|(a, b)| a.join(b)).collect()))
    }

    /// Meet the elements at each position, or return `None` if the lengths differ.
    pub(super) fn meet(self, other: Tuple) -> Option<Tuple> {
        let same = self.0.len() == other.0.len();
        same.then(|| Tuple::new(self.0.iter().zip(other.0).map(|(a, b)| a.meet(b)).collect()))
    }
}

impl fmt::Display for Tuple {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let elements: Vec<String> = self.0.iter().map(ToString::to_string).collect();
        write!(f, "({})", elements.join(", "))
    }
}

#[cfg(feature = "serde")]
impl serde::Serialize for Tuple {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.collect_seq(self.0)
    }
}

#[cfg(feature = "serde")]
impl<'de> serde::Deserialize<'de> for Tuple {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        Vec::<SquinType>::deserialize(deserializer).map(Tuple::new)
    }
}

impl SquinType {
    /// Return the types of the values that a kernel with this return type yields.
    ///
    /// A tuple names one value for each element, and any other type names one value.
    pub fn returns(self) -> Vec<SquinType> {
        match self {
            SquinType::Tuple(tuple) => tuple.elements().to_vec(),
            ty => vec![ty],
        }
    }
}
