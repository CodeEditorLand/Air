//! # LibraryAir::Configuration::AirConfiguration::Default3::DownloadConfig: download configuration

/// Download configuration.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DownloadConfiguration {
	/// Enable download service.
	#[serde(
		default = "crate::Configuration::AirConfiguration::Default3::DefaultDownloadEnabled::Fn"
	)]
	pub Enabled: bool,

	/// Maximum concurrent downloads
	/// Validation: Range [1, 50]
	/// Default: 5
	#[serde(
		default = "crate::Configuration::AirConfiguration::Default3::DefaultDownloadMaxConcurrent::Fn"
	)]
	pub MaxConcurrentDownloads: u32,

	/// Download timeout in seconds
	/// Validation: Range [10, 3600] (10 seconds to 1 hour)
	/// Default: 300
	#[serde(
		default = "crate::Configuration::AirConfiguration::Default4::DefaultDownloadTimeout::Fn"
	)]
	pub DownloadTimeoutSecs: u64,

	/// Maximum retry attempts
	/// Validation: Range [0, 10]
	/// Default: 3
	#[serde(
		default = "crate::Configuration::AirConfiguration::Default4::DefaultDownloadMaxRetries::Fn"
	)]
	pub MaxRetries: u32,

	/// Download cache directory (default `"~/.Air/cache"`).
	/// Checked only when `Enabled`: non-empty and passed to `ValidatePath`,
	/// which rejects empty paths, `..`, UNC/network prefixes and null bytes;
	/// absolute or home-relative form is not enforced.
	#[serde(
		default = "crate::Configuration::AirConfiguration::Default4::DefaultDownloadCacheDir::Fn"
	)]
	pub CacheDirectory: String,
}

use serde::{Deserialize, Serialize};
