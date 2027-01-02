//! # LibraryAir::Configuration::AirConfiguration::Default::AuthConfig: authentication configuration

/// Authentication configuration.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuthConfiguration {
	/// Enable authentication service.
	#[serde(
		default = "crate::Configuration::AirConfiguration::Default2::DefaultAuthEnabled::Fn"
	)]
	pub Enabled: bool,

	/// Path to credentials storage (default `"~/.Air/credentials"`).
	/// Checked only when `Enabled`: non-empty and passed to `ValidatePath`,
	/// which rejects empty paths, `..`, UNC/network prefixes and null bytes;
	/// absolute or home-relative form is not enforced.
	#[serde(
		default = "crate::Configuration::AirConfiguration::Default2::DefaultAuthCredentialsPath::Fn"
	)]
	pub CredentialsPath: String,

	/// Token expiration in hours
	/// Validation: Range [1, 8760] (1 hour to 1 year)
	/// Default: 24
	#[serde(
		default = "crate::Configuration::AirConfiguration::Default2::DefaultAuthTokenExpiration::Fn"
	)]
	pub TokenExpirationHours: u32,

	/// Maximum concurrent auth sessions
	/// Validation: Range [1, 1000]
	/// Default: 10
	#[serde(
		default = "crate::Configuration::AirConfiguration::Default2::DefaultAuthMaxSessions::Fn"
	)]
	pub MaxSessions: u32,
}

use serde::{Deserialize, Serialize};
