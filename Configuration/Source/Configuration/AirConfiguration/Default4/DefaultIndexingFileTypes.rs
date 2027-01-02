//! # LibraryAir::Configuration::AirConfiguration::Default4::DefaultIndexingFileTypes: returns the default list of file-type globs

/// Returns the default list of file-type globs.
pub(crate) fn Fn() -> Vec<String> {
	vec![
		"*.rs".to_string(),
		"*.ts".to_string(),
		"*.js".to_string(),
		"*.json".to_string(),
		"*.toml".to_string(),
		"*.md".to_string(),
	]
}

use serde::{Deserialize, Serialize};
