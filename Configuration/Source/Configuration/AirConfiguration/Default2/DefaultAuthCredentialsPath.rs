use serde::{Deserialize, Serialize};

/// Returns the default credentials path (`"~/.Air/credentials"`).
fn Fn() -> String { "~/.Air/credentials".to_string() }
