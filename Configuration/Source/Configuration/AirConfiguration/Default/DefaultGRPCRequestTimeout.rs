use serde::{Deserialize, Serialize};

/// Returns the default gRPC request timeout in seconds (`30`).
pub(crate) fn Fn() -> u64 { 30 }
