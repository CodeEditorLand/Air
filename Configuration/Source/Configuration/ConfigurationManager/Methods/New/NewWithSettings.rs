//! # Configuration::ConfigurationManager::Methods::New::NewWithSettings: create a manager with explicit backup and environment-prefix settings

impl ConfigurationConfigurationManager {
	/// Create a manager with explicit backup and environment-prefix settings.
	///
	/// `BackupDir` is `<parent>/.ConfigBackups` only when `EnableBackup` is
	/// true and the path has a parent.
	///
	/// # Errors
	///
	/// Never returns `Err` today; the `Result` is kept for the call site.
	pub fn NewWithSettings(
		ConfigPath: Option<String>,

		EnableBackup: bool,

		EnvironmentPrefix: String,
	) -> Result<Self> {
		let path = ConfigPath.map(PathBuf::from);

		let BackupDir = if EnableBackup {
			path.as_ref()
				.and_then(|p| p.parent())
				.map(|parent| parent.join(".ConfigBackups"))
		} else {
			None
		};

		Ok(Self {
			BackupDir,
			ConfigPath: path,
			EnableBackup,
			EnvironmentPrefix,
		})
	}
}

use std::{
	env,
	path::{Path, PathBuf},
};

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
