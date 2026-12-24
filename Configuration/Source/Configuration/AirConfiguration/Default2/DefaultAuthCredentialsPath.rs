use serde::{Deserialize, Serialize};

/// Returns the default credentials path (`"~/.Air/credentials"`).
pub(crate) fn Fn() -> String { "~/.Air/credentials".to_string() }
