//! # LibraryAir::Configuration::AirConfiguration::Default2::DefaultAuthCredentialsPath: returns the default credentials path (`"~/.Air/credentials"`)

/// Returns the default credentials path (`"~/.Air/credentials"`).
pub(crate) fn Fn() -> String { "~/.Air/credentials".to_string() }

use serde::{Deserialize, Serialize};
