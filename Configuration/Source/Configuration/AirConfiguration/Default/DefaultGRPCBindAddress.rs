use serde::{Deserialize, Serialize};

/// Returns the default gRPC bind address (`"[::1]:50053"`).
pub(crate) fn Fn() -> String { "[::1]:50053".to_string() }
