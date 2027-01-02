//! # Configuration::ConfigurationManager::Methods::New::New: create a manager for `ConfigPath` (or the default location when `None`), with backups enabled and prefix `AIR_`

impl ConfigurationConfigurationManager {
	/// Create a manager for `ConfigPath` (or the default location when
	/// `None`), with backups enabled and prefix `AIR_`.
	///
	/// `BackupDir` is `<parent>/.ConfigBackups` when the path has a parent.
	///
	/// # Errors
	///
	/// Never returns `Err` today; the `Result` is kept for the call site.
	pub fn New(ConfigPath: Option<String>) -> Result<Self> {
		let path = ConfigPath.map(PathBuf::from);

		let BackupDir = path
			.as_ref()
			.and_then(|p| p.parent())
			.map(|parent| parent.join(".ConfigBackups"));

		Ok(Self {
			BackupDir,
			ConfigPath: path,
			EnableBackup: true,
			EnvironmentPrefix: "AIR_".to_string(),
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
		ConfigurationManager::{
			ConfigurationConfigurationManager,
			New::Fn as New,
		},
		Schema::{
			GenerateSchema::Fn as GenerateSchema,
			Validate::Fn as ValidateAgainstSchema,
		},
	},
	DefaultConfigFile,
	Result,
	dev_log,
};
