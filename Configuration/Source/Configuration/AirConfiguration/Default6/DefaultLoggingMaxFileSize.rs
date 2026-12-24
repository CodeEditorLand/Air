use serde::{Deserialize, Serialize};

/// Returns the default maximum log file size in MB (`10`).
pub(crate) fn Fn() -> u32 { 10 }
