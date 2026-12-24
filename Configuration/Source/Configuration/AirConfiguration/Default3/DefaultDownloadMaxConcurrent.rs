use serde::{Deserialize, Serialize};

/// Returns the default concurrent download limit (`5`).
pub(crate) fn Fn() -> u32 { 5 }
