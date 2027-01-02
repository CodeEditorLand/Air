//! # Configuration::ConfigurationManager::Methods::Get::GetEnvironmentMappings: return the table of dotted configuration paths and the environment variable names that would override them, prefixed with `EnvironmentPrefix`

impl ConfigurationConfigurationManager {
	/// Return the table of dotted configuration paths and the environment
	/// variable names that would override them, prefixed with
	/// `EnvironmentPrefix`.
	///
	/// Eleven entries are returned; every one is read by
	/// `ApplyEnvironmentOverrides`.
	pub fn GetEnvironmentMappings(&self) -> BBTreeMap<String, String> {
		let prefix = &self.EnvironmentPrefix;

		let mut mappings = BBTreeMap::new();

		mappings.insert(
			"grpc.bind_address".to_string(),
			format!("{}GRPC_BIND_ADDRESS", prefix),
		);

		mappings.insert(
			"grpc.max_connections".to_string(),
			format!("{}GRPC_MAX_CONNECTIONS", prefix),
		);

		mappings.insert(
			"grpc.request_timeout_secs".to_string(),
			format!("{}GRPC_REQUEST_TIMEOUT_SECS", prefix),
		);

		mappings.insert(
			"authentication.enabled".to_string(),
			format!("{}AUTH_ENABLED", prefix),
		);

		mappings.insert(
			"authentication.credentials_path".to_string(),
			format!("{}AUTH_CREDENTIALS_PATH", prefix),
		);

		mappings.insert(
			"authentication.token_expiration_hours".to_string(),
			format!("{}AUTH_TOKEN_EXPIRATION_HOURS", prefix),
		);

		mappings.insert(
			"updates.enabled".to_string(),
			format!("{}UPDATE_ENABLED", prefix),
		);

		mappings.insert(
			"updates.auto_download".to_string(),
			format!("{}UPDATE_AUTO_DOWNLOAD", prefix),
		);

		mappings.insert(
			"updates.auto_install".to_string(),
			format!("{}UPDATE_AUTO_INSTALL", prefix),
		);

		mappings.insert(
			"logging.level".to_string(),
			format!("{}LOGGING_LEVEL", prefix),
		);

		mappings.insert(
			"logging.console_enabled".to_string(),
			format!("{}LOGGING_CONSOLE_ENABLED", prefix),
		);

		mappings
	}
}

use std::{
	env,
	path::{Path, PathBuf},
};

use serde::{Deserialize, Serialize};
use bbtree::unsync::BBTreeMap;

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
