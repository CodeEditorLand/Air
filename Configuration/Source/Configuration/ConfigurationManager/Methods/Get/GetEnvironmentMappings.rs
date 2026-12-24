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

impl Struct {
	/// Return the table of dotted configuration paths and the environment
	/// variable names that would override them, prefixed with
	/// `EnvironmentPrefix`.
	///
	/// Eleven entries are returned; every one is read by
	/// `ApplyEnvironmentOverrides`.
	pub fn GetEnvironmentMappings(&self) -> HashMap<String, String> {
		let prefix = &self.EnvironmentPrefix;

		let mut mappings = HashMap::new();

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
