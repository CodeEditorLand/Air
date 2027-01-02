//! # LibraryAir::Configuration::AirConfiguration::Default::DefaultSchemaVersion: returns the default schema version (`"1.0.0"`)

/// Returns the default schema version (`"1.0.0"`).
pub(crate) fn Fn() -> String { "1.0.0".to_string() }

use serde::{Deserialize, Serialize};
