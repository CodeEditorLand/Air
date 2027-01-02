//! # Configuration::ConfigurationManager::Methods::Is::IsValidAddress: check whether `addr` looks like `host:port` or `[IPv6]:port`

impl ConfigurationConfigurationManager {
	/// Check whether `addr` looks like `host:port` or `[IPv6]:port`.
	///
	/// The `host:port` form requires exactly one colon and a non-zero `u16`
	/// port; the bracketed form only checks that the string starts with `[`
	/// and contains `]:`, so its port is not validated.
	pub fn IsValidAddress(addr: &str) -> bool {
		// Check for IPv6 format: [IPv6]:port
		if addr.starts_with('[') && addr.contains("]:") {
			return true;
		}

		// Check for IPv4 or hostname format: host:port
		if addr.contains(':') {
			let parts: Vec<&str> = addr.split(':').collect();

			if parts.len() != 2 {
				return false;
			}

			// Validate port
			match parts[1].parse::<u16>() {
				Ok(port) => {
					return port > 0;
				},

				Err(_) => {},
			}

			return false;
		}

		false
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
