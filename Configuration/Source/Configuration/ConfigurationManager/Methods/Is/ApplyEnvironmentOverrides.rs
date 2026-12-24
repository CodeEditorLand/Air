impl Struct {
	/// Apply environment overrides to `config` for the eleven variables
	/// `GetEnvironmentMappings` names: `GRPC_BIND_ADDRESS`,
	/// `GRPC_MAX_CONNECTIONS`, `GRPC_REQUEST_TIMEOUT_SECS`, `AUTH_ENABLED`,
	/// `AUTH_CREDENTIALS_PATH`, `AUTH_TOKEN_EXPIRATION_HOURS`,
	/// `UPDATE_ENABLED`, `UPDATE_AUTO_DOWNLOAD`, `UPDATE_AUTO_INSTALL`,
	/// `LOGGING_LEVEL` and `LOGGING_CONSOLE_ENABLED`, each prefixed with
	/// `EnvironmentPrefix` (for example `AIR_GRPC_BIND_ADDRESS` for
	/// `grpc.bind_address`).
	///
	/// `LOGGING_LEVEL` is lower-cased before it is stored.
	///
	/// # Errors
	///
	/// Returns `AirError::Configuration` when a boolean or integer override
	/// fails to parse.
	pub(crate) fn ApplyEnvironmentOverrides(
		&self,

		config:&mut AirConfig,
	) -> Result<()> {
		let mut override_count = 0;

		// gRPC overrides
		match env::var(&format!("{}GRPC_BIND_ADDRESS", self.EnvironmentPrefix))
		{
			Ok(val) => {
				config.gRPC.BindAddress = val;

				override_count += 1;
			},

			Err(_) => {},
		}

		match env::var(&format!(
			"{}GRPC_MAX_CONNECTIONS",
			self.EnvironmentPrefix
		)) {
			Ok(val) => {
				config.gRPC.MaxConnections = val.parse().map_err(|e| {
					AirError::Configuration(format!(
						"Invalid GRPC_MAX_CONNECTIONS value: {}",
						e
					))
				})?;

				override_count += 1;
			},

			Err(_) => {},
		}

		match env::var(&format!(
			"{}GRPC_REQUEST_TIMEOUT_SECS",
			self.EnvironmentPrefix
		)) {
			Ok(val) => {
				config.gRPC.RequestTimeoutSecs = val.parse().map_err(|e| {
					AirError::Configuration(format!(
						"Invalid GRPC_REQUEST_TIMEOUT_SECS value: {}",
						e
					))
				})?;

				override_count += 1;
			},

			Err(_) => {},
		}

		// Authentication overrides
		match env::var(&format!("{}AUTH_ENABLED", self.EnvironmentPrefix)) {
			Ok(val) => {
				config.Authentication.Enabled = val.parse().map_err(|e| {
					AirError::Configuration(format!(
						"Invalid AUTH_ENABLED value: {}",
						e
					))
				})?;

				override_count += 1;
			},

			Err(_) => {},
		}

		match env::var(&format!(
			"{}AUTH_CREDENTIALS_PATH",
			self.EnvironmentPrefix
		)) {
			Ok(val) => {
				config.Authentication.CredentialsPath = val;

				override_count += 1;
			},

			Err(_) => {},
		}

		match env::var(&format!(
			"{}AUTH_TOKEN_EXPIRATION_HOURS",
			self.EnvironmentPrefix
		)) {
			Ok(val) => {
				config.Authentication.TokenExpirationHours =
					val.parse().map_err(|e| {
						AirError::Configuration(format!(
							"Invalid AUTH_TOKEN_EXPIRATION_HOURS value: {}",
							e
						))
					})?;

				override_count += 1;
			},

			Err(_) => {},
		}

		// Update overrides
		match env::var(&format!("{}UPDATE_ENABLED", self.EnvironmentPrefix)) {
			Ok(val) => {
				config.Updates.Enabled = val.parse().map_err(|e| {
					AirError::Configuration(format!(
						"Invalid UPDATE_ENABLED value: {}",
						e
					))
				})?;

				override_count += 1;
			},

			Err(_) => {},
		}

		match env::var(&format!(
			"{}UPDATE_AUTO_DOWNLOAD",
			self.EnvironmentPrefix
		)) {
			Ok(val) => {
				config.Updates.AutoDownload = val.parse().map_err(|e| {
					AirError::Configuration(format!(
						"Invalid UPDATE_AUTO_DOWNLOAD value: {}",
						e
					))
				})?;

				override_count += 1;
			},

			Err(_) => {},
		}

		match env::var(&format!(
			"{}UPDATE_AUTO_INSTALL",
			self.EnvironmentPrefix
		)) {
			Ok(val) => {
				config.Updates.AutoInstall = val.parse().map_err(|e| {
					AirError::Configuration(format!(
						"Invalid UPDATE_AUTO_INSTALL value: {}",
						e
					))
				})?;

				override_count += 1;
			},

			Err(_) => {},
		}

		// Logging overrides
		match env::var(&format!("{}LOGGING_LEVEL", self.EnvironmentPrefix)) {
			Ok(val) => {
				config.Logging.Level = val.to_lowercase();

				override_count += 1;
			},

			Err(_) => {},
		}

		match env::var(&format!(
			"{}LOGGING_CONSOLE_ENABLED",
			self.EnvironmentPrefix
		)) {
			Ok(val) => {
				config.Logging.ConsoleEnabled = val.parse().map_err(|e| {
					AirError::Configuration(format!(
						"Invalid LOGGING_CONSOLE_ENABLED value: {}",
						e
					))
				})?;

				override_count += 1;
			},

			Err(_) => {},
		}

		if override_count > 0 {
			dev_log!(
				"config",
				"Applied {} environment variable override(s)",
				override_count
			);
		}

		Ok(())
	}
}

use std::{
	collections::HashMap,
	env,
	path::{Path, PathBuf},
};
use sha2::Digest;
use serde::{Deserialize, Serialize};
use crate::AirError;
use crate::DefaultConfigFile;
use crate::Result;
use crate::dev_log;
use crate::Configuration::AirConfiguration::Default::AuthConfig::Struct as AuthConfig;
use crate::Configuration::AirConfiguration::Default3::DownloadConfig::Struct as DownloadConfig;
use crate::Configuration::AirConfiguration::Default4::IndexingConfig::Struct as IndexingConfig;
use crate::Configuration::AirConfiguration::Default5::LoggingConfig::Struct as LoggingConfig;
use crate::Configuration::AirConfiguration::Default6::PerformanceConfig::Struct as PerformanceConfig;
use crate::Configuration::AirConfiguration::Struct as AirConfig;
use crate::Configuration::AirConfiguration::Default2::UpdateConfig::Struct as UpdateConfig;
use crate::Configuration::AirConfiguration::Default::GRPCConfig::Struct as gRPCConfig;
use crate::Configuration::Schema::GenerateSchema::Fn as GenerateSchema;
use crate::Configuration::Schema::Validate::Fn as ValidateAgainstSchema;
use crate::Configuration::ConfigurationManager::Struct;
