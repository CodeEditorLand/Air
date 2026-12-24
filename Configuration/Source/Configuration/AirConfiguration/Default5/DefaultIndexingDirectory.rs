use serde::{Deserialize, Serialize};

/// Returns the default index directory (`"~/.Air/index"`).
pub(crate) fn Fn() -> String { "~/.Air/index".to_string() }
