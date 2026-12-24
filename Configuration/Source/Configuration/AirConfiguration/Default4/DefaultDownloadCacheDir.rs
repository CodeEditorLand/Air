use serde::{Deserialize, Serialize};

/// Returns the default cache directory (`"~/.Air/cache"`).
fn Fn() -> String { "~/.Air/cache".to_string() }
