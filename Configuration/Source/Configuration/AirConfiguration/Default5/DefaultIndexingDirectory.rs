//! # LibraryAir::Configuration::AirConfiguration::Default5::DefaultIndexingDirectory: returns the default index directory (`"~/.Air/index"`)

/// Returns the default index directory (`"~/.Air/index"`).
pub(crate) fn Fn() -> String { "~/.Air/index".to_string() }

use serde::{Deserialize, Serialize};
