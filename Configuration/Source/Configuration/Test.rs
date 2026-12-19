//! # Configuration::Test: the configuration tests
//!
//! ## Contract
//!
//! - Proves `AirConfiguration::default()` yields schema `1.0.0`, profile
//!   `dev`, authentication and console logging on.
//! - Proves `GetProfileDefaults` sets `dev` logging to `debug` and `prod` to
//!   `warn` with console logging off.
//! - Proves `ExpandPath` expands `~` against the home directory and leaves
//!   absolute paths alone, and that `ValidatePath` rejects `..` and empty
//!   paths.
//! - Proves `IsValidAddress` accepts `[::1]:50053`, `127.0.0.1:50053` and
//!   `localhost:50053` and rejects `invalid`; `IsValidURL` accepts `https://`
//!   and `http://` URLs and rejects `not-a-url`.
//! - Proves JSON export and import round-trip a configuration and that
//!   `ComputeHash` is stable for equal configurations and changes when a
//!   field changes.
//! - Proves `GenerateSchema` returns an object carrying `$schema` and
//!   `properties`.
//! - `MUST NOT` ship: the parent declares `mod Test` under `#[cfg(test)]`,
//!   so the suite compiles only under test (mechanism: `cfg` attribute).
//!
//! ## Limits
//!
//! - `IsValidURL` accepts `http://`; the HTTPS requirement for update servers
//!   is enforced by the configuration validators, not by URL syntax.

use super::*;

#[cfg(test)]
mod Test {
	use std::path::PathBuf;

	use super::*;

	/// Assert the default configuration has schema `1.0.0`, profile `dev`
	/// and authentication and console logging enabled.
	#[test]
	fn test_default_configuration() {
		let config = AirConfiguration::Struct::default();

		assert_eq!(config.SchemaVersion, "1.0.0");

		assert_eq!(config.Profile, "dev");

		assert!(config.Authentication.Enabled);

		assert!(config.Logging.ConsoleEnabled);
	}

	/// Assert `dev` defaults to `debug` logging and `prod` to `warn` with
	/// console logging disabled.
	#[test]
	fn test_profile_defaults() {
		let DevConfig = ConfigurationManager::GetProfileDefaults("dev");

		assert_eq!(DevConfig.Profile, "dev");

		assert_eq!(DevConfig.Logging.Level, "debug");

		let ProdConfig = ConfigurationManager::GetProfileDefaults("prod");

		assert_eq!(ProdConfig.Profile, "prod");

		assert_eq!(ProdConfig.Logging.Level, "warn");

		assert!(!ProdConfig.Logging.ConsoleEnabled);
	}

	/// Assert `ExpandPath` expands `~/` against the home directory and
	/// returns absolute paths unchanged.
	#[test]
	fn test_path_expansion() {
		let Home = dirs::home_dir().expect("Cannot determine home directory");

		let Expanded =
			ConfigurationManager::Struct::ExpandPath("~/test").unwrap();

		assert_eq!(Expanded, Home.join("test"));

		let Absolute =
			ConfigurationManager::Struct::ExpandPath("/tmp/test").unwrap();

		assert_eq!(Absolute, PathBuf::from("/tmp/test"));
	}

	/// Assert `IsValidAddress` accepts IPv6, IPv4 and hostname forms with a
	/// port and rejects a bare word.
	#[test]
	fn test_address_validation() {
		assert!(ConfigurationManager::Struct::IsValidAddress("[::1]:50053"));

		assert!(ConfigurationManager::Struct::IsValidAddress(
			"127.0.0.1:50053"
		));

		assert!(ConfigurationManager::Struct::IsValidAddress(
			"localhost:50053"
		));

		assert!(!ConfigurationManager::Struct::IsValidAddress("invalid"));
	}

	/// Assert `IsValidURL` checks URL syntax only, accepting `http://` as
	/// well as `https://`.
	#[test]
	fn test_url_validation() {
		assert!(ConfigurationManager::Struct::IsValidURL(
			"https://example.com"
		));

		assert!(ConfigurationManager::Struct::IsValidURL(
			"https://updates.editor.land"
		));

		assert!(!ConfigurationManager::Struct::IsValidURL("not-a-url"));

		// `IsValidURL` only checks URL syntax; the HTTPS requirement for update
		// servers is enforced separately by the configuration validators.
		assert!(ConfigurationManager::Struct::IsValidURL(
			"http://insecure.com"
		));
	}

	/// Assert `ValidatePath` accepts `~/config` and `/tmp/config` and rejects
	/// `../escaped` and the empty path.
	#[test]
	fn test_path_validation() {
		let manager = ConfigurationManager::New(None).unwrap();

		assert!(manager.ValidatePath("~/config").is_ok());

		assert!(manager.ValidatePath("/tmp/config").is_ok());

		assert!(manager.ValidatePath("../escaped").is_err());

		assert!(manager.ValidatePath("").is_err());
	}

	/// Assert JSON export followed by import preserves `SchemaVersion`,
	/// `Profile` and `gRPC.BindAddress`.
	#[tokio::test]
	async fn test_export_import_json() {
		let config = AirConfiguration::Struct::default();

		let json_str = ConfigurationManager::ExportToJSON(&config).unwrap();

		let imported = ConfigurationManager::ImportFromJSON(&json_str).unwrap();

		assert_eq!(imported.SchemaVersion, config.SchemaVersion);

		assert_eq!(imported.Profile, config.Profile);

		assert_eq!(imported.gRPC.BindAddress, config.gRPC.BindAddress);
	}

	/// Assert `ComputeHash` is equal for equal configurations and differs
	/// after a field changes.
	#[test]
	fn test_compute_hash() {
		let config = AirConfiguration::Struct::default();

		let hash1 = ConfigurationManager::Struct::ComputeHash(&config).unwrap();

		let hash2 = ConfigurationManager::Struct::ComputeHash(&config).unwrap();

		assert_eq!(hash1, hash2);

		let mut modified = config;

		modified.gRPC.BindAddress = "[::1]:50054".to_string();

		let hash3 =
			ConfigurationManager::Struct::ComputeHash(&modified).unwrap();

		assert_ne!(hash1, hash3);
	}

	/// Assert `GenerateSchema` returns an object with `$schema` and
	/// `properties`.
	#[test]
	fn test_generate_schema() {
		let Schema = Schema::GenerateSchema();

		assert!(Schema.is_object());

		assert!(Schema.get("$schema").is_some());

		assert!(Schema.get("properties").is_some());
	}
}
