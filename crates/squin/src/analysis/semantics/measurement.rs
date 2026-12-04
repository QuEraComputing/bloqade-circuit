//! Give the measurement statements their forward rules.

use crate::ir::dialects::measurement::{IsLost, IsOne, IsZero};

untracked!(
    IsZero => answer,
    IsOne => answer,
    IsLost => answer,
);
