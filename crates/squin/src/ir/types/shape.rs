//! Define the shape of a tensor.
//!
//! A shape lists the length of each axis. The crate keeps one shared copy of
//! each shape, so a `Shape` is a small value that the code copies freely.

use std::collections::HashSet;
use std::fmt;
use std::sync::{Mutex, OnceLock};

use super::Length;

/// Store tensor dimensions in order from the outermost axis to the innermost axis.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Shape(&'static [Length]);

impl Shape {
    /// Share equal shapes so that a Squin type stays small enough to copy.
    pub fn new(dimensions: &[Length]) -> Result<Self, &'static str> {
        if dimensions.is_empty() {
            return Err("A tensor needs at least one dimension.");
        }
        if !dimensions.contains(&Length::Known(0)) && Self::known_product(dimensions).is_none() {
            return Err("The product of the known tensor dimensions exceeds u64.");
        }
        static SHAPES: OnceLock<Mutex<HashSet<&'static [Length]>>> = OnceLock::new();
        let mut shapes = SHAPES.get_or_init(Default::default).lock().unwrap();
        if let Some(existing) = shapes.get(dimensions) {
            return Ok(Self(existing));
        }
        let shared = Box::leak(dimensions.to_vec().into_boxed_slice());
        shapes.insert(shared);
        Ok(Self(shared))
    }

    /// Return the length of each axis, from the outermost axis to the innermost axis.
    pub fn dimensions(self) -> &'static [Length] {
        self.0
    }

    /// Multiply the known lengths of `dims`, or return `None` if the product overflows `u64`.
    fn known_product(dims: &[Length]) -> Option<u64> {
        dims.iter().try_fold(1u64, |n, axis| match axis {
            Length::Known(size) => n.checked_mul(*size),
            Length::Any => Some(n),
        })
    }

    /// Return the number of elements, which is `Any` if an axis has the length `Any` and no axis has the length 0.
    pub fn size(self) -> Length {
        if self.0.contains(&Length::Known(0)) {
            Length::Known(0)
        } else if self.0.contains(&Length::Any) {
            Length::Any
        } else {
            Length::Known(Self::known_product(self.0).unwrap())
        }
    }

    /// Tell whether a tensor of this shape can hold `size` elements.
    pub fn accepts_size(self, size: u64) -> bool {
        match self.size() {
            Length::Known(n) => n == size,
            Length::Any => size.is_multiple_of(Self::known_product(self.0).unwrap()),
        }
    }

    /// Return the row-major offset when all dimensions and coordinates fit.
    pub fn offset(self, coordinates: &[u64]) -> Option<u64> {
        if coordinates.len() != self.0.len() || self.0.contains(&Length::Known(0)) {
            return None;
        }
        self.0
            .iter()
            .zip(coordinates)
            .try_fold(0u64, |offset, (dim, &index)| {
                let Length::Known(size) = *dim else {
                    return None;
                };
                (index < size).then(|| offset * size + index)
            })
    }

    /// Return the signed element count when each axis fits a Squin index.
    pub fn index_limit(self) -> Option<i64> {
        if !self
            .0
            .iter()
            .all(|dim| matches!(dim, Length::Known(n) if i64::try_from(*n).is_ok()))
        {
            return None;
        }
        match self.size() {
            Length::Known(n) => i64::try_from(n).ok(),
            Length::Any => None,
        }
    }

    /// Return the first offset past the tensor if a coordinate lies outside its axis.
    pub fn checked_index(self, coordinates: &[i64]) -> Option<i64> {
        let limit = self.index_limit()?;
        let coords: Option<Vec<u64>> = coordinates.iter().map(|&n| u64::try_from(n).ok()).collect();
        Some(
            coords
                .and_then(|coords| self.offset(&coords))
                .map_or(limit, |n| n as i64),
        )
    }

    /// Tell whether every tensor of this shape also has the shape `other`.
    pub(super) fn is_subseteq(self, other: Self) -> bool {
        self.0.len() == other.0.len() && self.0.iter().zip(other.0).all(|(a, b)| a.is_subseteq(*b))
    }

    /// Return the smallest shape that holds both shapes, or `None` if no such shape exists.
    pub(super) fn join(self, other: Self) -> Option<Self> {
        if self == other {
            return Some(self);
        }
        if self.0.len() != other.0.len() {
            return None;
        }
        let dims: Vec<_> = self
            .0
            .iter()
            .zip(other.0)
            .map(|(a, b)| a.join(*b))
            .collect();
        Self::new(&dims).ok()
    }

    /// Return the largest shape that both shapes hold, or `None` if no such shape exists.
    pub(super) fn meet(self, other: Self) -> Option<Self> {
        if self == other {
            return Some(self);
        }
        if self.0.len() != other.0.len() {
            return None;
        }
        let dims: Option<Vec<_>> = self
            .0
            .iter()
            .zip(other.0)
            .map(|(a, b)| a.meet(*b))
            .collect();
        Self::new(&dims?).ok()
    }
}

impl From<Length> for Shape {
    fn from(len: Length) -> Self {
        Self::new(&[len]).unwrap()
    }
}

impl fmt::Display for Shape {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let dims: Vec<_> = self.0.iter().map(ToString::to_string).collect();
        f.write_str(&dims.join(", "))
    }
}

#[cfg(feature = "serde")]
impl serde::Serialize for Shape {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.collect_seq(self.0)
    }
}

#[cfg(feature = "serde")]
impl<'de> serde::Deserialize<'de> for Shape {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let dims = Vec::<Length>::deserialize(deserializer)?;
        Self::new(&dims).map_err(serde::de::Error::custom)
    }
}
