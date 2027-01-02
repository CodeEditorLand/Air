//! # Configuration::ConfigurationManager::Methods::Is::ApplyEnvironmentOverrides: apply the eleven environment overrides named by `GetEnvironmentMappings` to `config`, each prefixed with `EnvironmentPrefix`

impl ConfigurationConfigurationManager {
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

		config: &mut AirConfig,
	) -> Result<()> {
		let mut override_count = 0;

		// gRPC overrides
		match Hosted::Environment::Read::String(&format!(
			"{}GRPC_BIND_ADDRESS",
			self.EnvironmentPrefix
		)) {
			Some(val) => {
				config.gRPC.BindAddress = val;

				override_count += 1;
			},

			None => {},
		}

		match Hosted::Environment::Read::String(&format!(
			"{}GRPC_MAX_CONNECTIONS",
			self.EnvironmentPrefix
		)) {
			Some(val) => {
				config.gRPC.MaxConnections = val.parse().map_err(|e| {
					AirError::Configuration(format!(
						"Invalid GRPC_MAX_CONNECTIONS value: {}",
						e
					))
				})?;

				override_count += 1;
			},

			None => {},
		}

		match Hosted::Environment::Read::String(&format!(
			"{}GRPC_REQUEST_TIMEOUT_SECS",
			self.EnvironmentPrefix
		)) {
			Some(val) => {
				config.gRPC.RequestTimeoutSecs = val.parse().map_err(|e| {
					AirError::Configuration(format!(
						"Invalid GRPC_REQUEST_TIMEOUT_SECS value: {}",
						e
					))
				})?;

				override_count += 1;
			},

			None => {},
		}

		// Authentication overrides
		match Hosted::Environment::Read::String(&format!(
			"{}AUTH_ENABLED",
			self.EnvironmentPrefix
		)) {
			Some(val) => {
				config.Authentication.Enabled = val.parse().map_err(|e| {
					AirError::Configuration(format!(
						"Invalid AUTH_ENABLED value: {}",
						e
					))
				})?;

				override_count += 1;
			},

			None => {},
		}

		match Hosted::Environment::Read::String(&format!(
			"{}AUTH_CREDENTIALS_PATH",
			self.EnvironmentPrefix
		)) {
			Some(val) => {
				config.Authentication.CredentialsPath = val;

				override_count += 1;
			},

			None => {},
		}

		match Hosted::Environment::Read::String(&format!(
			"{}AUTH_TOKEN_EXPIRATION_HOURS",
			self.EnvironmentPrefix
		)) {
			Some(val) => {
				config.Authentication.TokenExpirationHours =
					val.parse().map_err(|e| {
						AirError::Configuration(format!(
							"Invalid AUTH_TOKEN_EXPIRATION_HOURS value: {}",
							e
						))
					})?;

				override_count += 1;
			},

			None => {},
		}

		// Update overrides
		match Hosted::Environment::Read::String(&format!(
			"{}UPDATE_ENABLED",
			self.EnvironmentPrefix
		)) {
			Some(val) => {
				config.Updates.Enabled = val.parse().map_err(|e| {
					AirError::Configuration(format!(
						"Invalid UPDATE_ENABLED value: {}",
						e
					))
				})?;

				override_count += 1;
			},

			None => {},
		}

		match Hosted::Environment::Read::String(&format!(
			"{}UPDATE_AUTO_DOWNLOAD",
			self.EnvironmentPrefix
		)) {
			Some(val) => {
				config.Updates.AutoDownload = val.parse().map_err(|e| {
					AirError::Configuration(format!(
						"Invalid UPDATE_AUTO_DOWNLOAD value: {}",
						e
					))
				})?;

				override_count += 1;
			},

			None => {},
		}

		match Hosted::Environment::Read::String(&format!(
			"{}UPDATE_AUTO_INSTALL",
			self.EnvironmentPrefix
		)) {
			Some(val) => {
				config.Updates.AutoInstall = val.parse().map_err(|e| {
					AirError::Configuration(format!(
						"Invalid UPDATE_AUTO_INSTALL value: {}",
						e
					))
				})?;

				override_count += 1;
			},

			None => {},
		}

		// Logging overrides
		match Hosted::Environment::Read::String(&format!(
			"{}LOGGING_LEVEL",
			self.EnvironmentPrefix
		)) {
			Some(val) => {
				config.Logging.Level = val.to_lowercase();

				override_count += 1;
			},

			None => {},
		}

		match Hosted::Environment::Read::String(&format!(
			"{}LOGGING_CONSOLE_ENABLED",
			self.EnvironmentPrefix
		)) {
			Some(val) => {
				config.Logging.ConsoleEnabled = val.parse().map_err(|e| {
					AirError::Configuration(format!(
						"Invalid LOGGING_CONSOLE_ENABLED value: {}",
						e
					))
				})?;

				override_count += 1;
			},

			None => {},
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

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::{
	AirError,
	Configuration::{
		AirConfiguration::{
			ConfigurationAirConfiguration as AirConfig,
			Default::{
				AuthConfig::AuthConfiguration as AuthConfig,
				gRPCConfig::gRPCConfiguration as gRPCConfig,
			},
			Default2::UpdateConfig::UpdateConfiguration as UpdateConfig,
			Default3::DownloadConfig::DownloadConfiguration as DownloadConfig,
			Default4::IndexingConfig::IndexingConfiguration as IndexingConfig,
			Default5::LoggingConfig::LoggingConfiguration as LoggingConfig,
			Default6::PerformanceConfig::PerformanceConfiguration as PerformanceConfig,
		},
		ConfigurationManager::ConfigurationConfigurationManager,
		Schema::{
			GenerateSchema::Fn as GenerateSchema,
			Validate::Fn as ValidateAgainstSchema,
		},
	},
	DefaultConfigFile,
	Result,
	dev_log,
};
