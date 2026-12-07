//! Generate the trait impls that repeat for each statement.

/// Implement `Threads` for each listed statement as a statement that continues none of its operands.
///
/// `no_threads!(Alloc, Free);` makes `threads` return no pairs for `Alloc`
/// and for `Free`.
macro_rules! no_threads {
    ($($statement:ty),+ $(,)?) => {
        $(impl $crate::ir::traits::Threads for $statement {
            fn threads(&self) -> $crate::ir::traits::Pairs {
                $crate::ir::traits::Pairs::new()
            }
        })+
    };
}

/// Implement `Threads` for an enum that wraps one statement in each variant.
///
/// The method forwards to the statement of the variant. For example,
/// `delegate!(QubitOp { Alloc, Free });` makes `QubitOp::Alloc(inner).threads()`
/// return `inner.threads()`.
macro_rules! delegate {
    ($wrapper:ty { $($variant:ident),+ $(,)? }) => {
        impl $crate::ir::traits::Threads for $wrapper {
            fn threads(&self) -> $crate::ir::traits::Pairs {
                match self {
                    $(Self::$variant(inner) => inner.threads(),)+
                }
            }
        }
    };
}

pub(crate) use {delegate, no_threads};
