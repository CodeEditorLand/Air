//! # LibraryAir::Configuration::AirConfiguration::Default5::DefaultLoggingFilePath: returns the default log file path

/// Returns the default log file path.
pub(crate) fn Fn() -> Option<String> { Some("~/.Air/logs/Air.log".to_string()) }

use serde::{Deserialize, Serialize};
