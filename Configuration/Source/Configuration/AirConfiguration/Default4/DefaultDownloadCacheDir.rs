//! # LibraryAir::Configuration::AirConfiguration::Default4::DefaultDownloadCacheDir: returns the default cache directory (`"~/.Air/cache"`)

/// Returns the default cache directory (`"~/.Air/cache"`).
pub(crate) fn Fn() -> String { "~/.Air/cache".to_string() }

use serde::{Deserialize, Serialize};
