use serde::{Deserialize, Serialize};

/// Returns the default maximum retained log files (`5`).
pub(crate) fn Fn() -> u32 { 5 }
