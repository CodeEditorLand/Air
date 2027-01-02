//! # LibraryAir::Configuration::AirConfiguration::Default2::UpdateConfig: update configuration

/// Update configuration.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateConfiguration {
	/// Enable update service.
	#[serde(
		default = "crate::Configuration::AirConfiguration::Default2::DefaultUpdateEnabled::Fn"
	)]
	pub Enabled: bool,

	/// Update check interval in hours (default `6`).
	/// Validation: range [1, 168] (1 hour to 1 week).
	#[serde(
		default = "crate::Configuration::AirConfiguration::Default2::DefaultUpdateCheckInterval::Fn"
	)]
	pub CheckIntervalHours: u32,

	/// Update server URL (default `<https://update.editor.land>`).
	/// Checked only when `Enabled`: non-empty, `https://` prefix and a
	/// parseable URL.
	#[serde(
		default = "crate::Configuration::AirConfiguration::Default3::DefaultUpdateServerURL::Fn"
	)]
	pub UpdateServerURL: String,

	/// Auto-download updates
	#[serde(
		default = "crate::Configuration::AirConfiguration::Default3::DefaultUpdateAutoDownload::Fn"
	)]
	pub AutoDownload: bool,

	/// Auto-install updates
	/// Warning: Use with caution in production
	#[serde(
		default = "crate::Configuration::AirConfiguration::Default3::DefaultUpdateAutoInstall::Fn"
	)]
	pub AutoInstall: bool,

	/// Update channel (default `"stable"`).
	/// Not validated by `ValidateUpdateConfig`.
	#[serde(
		default = "crate::Configuration::AirConfiguration::Default3::DefaultUpdateChannel::Fn"
	)]
	pub Channel: String,
}

use serde::{Deserialize, Serialize};
