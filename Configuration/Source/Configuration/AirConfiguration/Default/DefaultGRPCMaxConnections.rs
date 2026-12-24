use serde::{Deserialize, Serialize};

/// Returns the default gRPC connection limit (`100`).
pub(crate) fn Fn() -> u32 { 100 }
