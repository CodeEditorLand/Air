pub mod Load;

pub mod ExportToJSON;

pub mod ImportFromJSON;

pub mod New;

/// Air configuration manager: file, environment and validation lifecycle.
pub struct ConfigurationConfigurationManager {
	/// Path to the configuration file; `None` means the default location.
	ConfigPath:Option<PathBuf>,

	/// Directory holding timestamped backups.
	BackupDir:Option<PathBuf>,

	/// Whether an existing file is backed up before a save.
	EnableBackup:bool,

	/// Prefix for environment-variable overrides.
	EnvironmentPrefix:String,
}

pub type Struct = ConfigurationConfigurationManager;

use std::{env, path::{Path, PathBuf}};

use serde::{Deserialize, Serialize};

use crate::
{
	AirError,
	Configuration::
{
		AirConfiguration::
		{
			Default::
			{
				AuthConfig::AuthConfiguration as AuthConfig,
				gRPCConfig::gRPCConfiguration as gRPCConfig,
			},
			Default2::UpdateConfig::UpdateConfiguration as UpdateConfig,
			Default3::DownloadConfig::DownloadConfiguration as DownloadConfig,
			Default4::IndexingConfig::IndexingConfiguration as IndexingConfig,
			Default5::LoggingConfig::LoggingConfiguration as LoggingConfig,
			Default6::PerformanceConfig::PerformanceConfiguration as PerformanceConfig,
		},
	},
	AirError,
	Result,
};

#[cfg(test)]
mod tests {
	fn Session(
		id:&str,
		url:&str,
		complete:bool,
		cancelled:bool,
) -> DownloadSession {
	DownloadSession {
		session_id:id.to_string(),
		download_url:url.to_string(),
		temp_path:PathBuf::from(format!("/tmp/{}", id)),
		downloaded_bytes:10,
		total_bytes:100,
		complete,
		cancelled,
	}
}

	#[test]
	fn selects_incomplete_non_cancelled_matching_session() {
		let sessions = vec![
		Session("done", "https://example.test/a", true, false),
		Session("cancelled", "https://example.test/a", false, true),
		Session("other", "https://example.test/b", false, false),
		Session("live", "https://example.test/a", false, false),
	];

		assert_eq!(
		SelectResumableSession(sessions.iter(), "https://example.test/a")
			.map(|session| session.session_id.as_str()),
		Some("live")
	);

		assert!(
		SelectResumableSession(
			sessions.iter(),
			"https://example.test/missing"
		)
		.is_none()
	);
	}

	use super::*;
	use crate::Updates::Manager::UpdateManager::SelectResumableSession::Fn as SelectResumableSession;
}

use std::{env, path::{Path, PathBuf}};
use serde::{Deserialize, Serialize};
use tokio::
{
	sync::{Mutex, RwLock},
	time::sleep,
};
use md5;