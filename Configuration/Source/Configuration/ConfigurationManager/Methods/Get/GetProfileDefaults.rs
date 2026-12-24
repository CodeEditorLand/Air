impl Struct {
	/// Return the preset for `profile`: `prod` sets `warn` logging with
	/// console off and 1024 MB / 80 %, `staging` sets `info` and 768 MB /
	/// 70 %, and `dev`, `custom` or any unknown name get `debug`, console on
	/// and 512 MB / 50 %.
	///
	/// The profile name is stored as given and is not validated here.
	pub fn GetProfileDefaults(profile:&str) -> AirConfig {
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
use crate::Configuration::ConfigurationManager::GetProfileDefaults::Fn as GetProfileDefaults;
use crate::Configuration::ConfigurationManager::Struct;
