//! # LibraryAir::Configuration::AirConfiguration::Default4::IndexingConfig: indexing configuration

/// Indexing configuration.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IndexingConfiguration {
	/// Enable indexing service.
	#[serde(
		default = "crate::Configuration::AirConfiguration::Default4::DefaultIndexingEnabled::Fn"
	)]
	pub Enabled: bool,

	/// Maximum file size to index (MB)
	/// Validation: Range [1, 1024] (1MB to 1GB)
	/// Default: 10
	#[serde(
		default = "crate::Configuration::AirConfiguration::Default4::DefaultIndexingMaxFileSize::Fn"
	)]
	pub MaxFileSizeMb: u32,

	/// File types to index (default: common source-code globs).
	/// Checked only when `Enabled`: the list must be non-empty and each entry
	/// non-empty; glob syntax is not validated (an entry without `*` logs a
	/// warning).
	#[serde(
		default = "crate::Configuration::AirConfiguration::Default4::DefaultIndexingFileTypes::Fn"
	)]
	pub FileTypes: Vec<String>,

	/// Index update interval in minutes (default `30`).
	/// Validation: range [1, 1440] (1 minute to 1 day).
	#[serde(
		default = "crate::Configuration::AirConfiguration::Default5::DefaultIndexingUpdateInterval::Fn"
	)]
	pub UpdateIntervalMinutes: u32,

	/// Index storage directory (default `"~/.Air/index"`).
	/// Checked only when `Enabled`: non-empty and passed to `ValidatePath`,
	/// which rejects empty paths, `..`, UNC/network prefixes and null bytes;
	/// absolute or home-relative form is not enforced.
	#[serde(
		default = "crate::Configuration::AirConfiguration::Default5::DefaultIndexingDirectory::Fn"
	)]
	pub IndexDirectory: String,

	/// Maximum parallel indexing operations (default `10`).
	/// Not validated by `ValidateIndexingConfig`.
	#[serde(
		default = "crate::Configuration::AirConfiguration::Default5::DefaultMaxParallelIndexing::Fn"
	)]
	pub MaxParallelIndexing: u32,
}

use serde::{Deserialize, Serialize};
