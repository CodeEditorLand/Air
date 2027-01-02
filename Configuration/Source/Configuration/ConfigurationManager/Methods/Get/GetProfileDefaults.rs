//! # Configuration::ConfigurationManager::Methods::Get::GetProfileDefaults: return the `prod`, `staging` or default profile preset for log level, console output and memory/CPU limits

impl ConfigurationConfigurationManager {
	/// Return the preset for `profile`: `prod` sets `warn` logging with
	/// console off and 1024 MB / 80 %, `staging` sets `info` and 768 MB /
	/// 70 %, and `dev`, `custom` or any unknown name get `debug`, console on
	/// and 512 MB / 50 %.
	///
	/// The profile name is stored as given and is not validated here.
	pub fn GetProfileDefaults(profile: &str) -> AirConfig {
		let mut config = AirConfig::default();

		config.Profile = profile.to_string();

		match profile {
			"prod" => {
				config.Logging.Level = "warn".to_string();

				config.Logging.ConsoleEnabled = false;

				config.Performance.MemoryLimitMb = 1024;

				config.Performance.CPULimitPercent = 80;
			},

			"staging" => {
				config.Logging.Level = "info".to_string();

				config.Performance.MemoryLimitMb = 768;

				config.Performance.CPULimitPercent = 70;
			},

			"dev" | _ => {
				// Dev defaults are already set
				config.Logging.Level = "debug".to_string();

				config.Logging.ConsoleEnabled = true;

				config.Performance.MemoryLimitMb = 512;

				config.Performance.CPULimitPercent = 50;
			},
		}

		config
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
			GetProfileDefaults::Fn as GetProfileDefaults,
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
