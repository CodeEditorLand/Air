//! # Configuration::ConfigurationManager: Air's configuration lifecycle
//!
//! ## Contract
//!
//! - `Struct::New(<ConfigPath>) -> Result<Struct>`: manager with backup on and
//!   environment prefix `AIR_`; `NewWithSettings` sets both explicitly.
//! - `ConfigPath(&self) -> Result<PathBuf>`: the explicit config path when one
//!   was supplied, else `<config_dir>/Air/Air.toml`.
//! - `LoadConfiguration(&self) -> Result<AirConfig>`: code defaults, then the
//!   TOML file when present, then environment overrides, then `SchemaValidate`
//!   and `ValidateConfiguration`.
//! - `SaveConfiguration(&self, <Config>) -> Result<()>`: validates, backs up an
//!   existing file when backup is on, writes a `.tmp` sibling and renames it
//!   over the config path.
//! - `RollbackConfiguration(&self) -> Result<PathBuf>`: copies the most
//!   recently modified file in `.ConfigBackups` over the config path and
//!   returns that backup's path.
//! - `ValidatePath(&self, <Path>) -> Result<()>`: rejects an empty path, `..`,
//!   `\\` or `//` prefixes and NUL bytes.
//! - `IsValidAddress(<Addr>) -> bool`: `host:port` with a non-zero `u16` port,
//!   or a string starting `[` and containing `]:`.
//! - `IsValidURL(<URL>) -> bool`: `url::Url::parse` succeeds; any scheme is
//!   accepted.
//! - `GetProfileDefaults(<Profile>) -> AirConfig`, `ExpandPath(<Path>) ->
//!   Result<PathBuf>`, `ComputeHash(<Config>) -> Result<String>`,
//!   `ExportToJSON`/`ImportFromJSON`, `GetEnvironmentMappings(&self) ->
//!   BBTreeMap<String, String>`: profile presets, `~` expansion, SHA-256 of the
//!   pretty TOML, JSON round-trip and the environment-variable name table.
//! - `MUST NOT` persist a configuration that fails `ValidateConfiguration`
//!   (mechanism: validation before the write in `SaveConfiguration`).
//! - Refuses `<Path>` containing `..` (mechanism: `Result` from
//!   `ValidatePath`).
//!
//! ## Limits
//!
//! - `SchemaValidate` applies the generated Draft-07 schema through
//!   `Schema::Validate` (type, enum, pattern, minimum, maximum, required,
//!   properties, items and `format: hostname-port`); keywords outside that set
//!   (`oneOf`, `allOf`, `$ref`, `additionalProperties`) are not enforced.
//! - `ApplyEnvironmentOverrides` reads every variable `GetEnvironmentMappings`
//!   names: `GRPC_BIND_ADDRESS`, `GRPC_MAX_CONNECTIONS`,
//!   `GRPC_REQUEST_TIMEOUT_SECS`, `AUTH_ENABLED`, `AUTH_CREDENTIALS_PATH`,
//!   `AUTH_TOKEN_EXPIRATION_HOURS`, `UPDATE_ENABLED`, `UPDATE_AUTO_DOWNLOAD`,
//!   `UPDATE_AUTO_INSTALL`, `LOGGING_LEVEL` and `LOGGING_CONSOLE_ENABLED`.
//! - `GetProfileDefaults` maps `custom` and any unknown name to the `dev`
//!   preset.
//! - `New` and `NewWithSettings` never fail today; their `Result` stays.
//! - `ComputeHash` hashes the pretty TOML serialisation, so a change in
//!   serialisation changes the digest.
//! - `ImportFromJSON` validates through a temporary manager with the default
//!   environment prefix; it does not read environment overrides.
//! - The free functions at the foot of the file delegate to the same methods
//!   for callers that do not hold a manager.

pub mod Methods;

pub mod GetProfileDefaults;

pub mod New;

pub mod ExportToJSON;

pub mod ImportFromJSON;

pub mod Load;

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

use crate::{
	AirError,
	Configuration::{
		AirConfiguration::{
			Default::{
				AuthConfig::AuthConfiguration as AuthConfig,
				gRPCConfig::gRPCConfiguration as gRPCConfig,
			},
			Default2::UpdateConfig::UpdateConfiguration as UpdateConfig,
			Default3::DownloadConfig::DownloadConfiguration as DownloadConfig,
			Default4::IndexingConfig::IndexingConfiguration as IndexingConfig,
			Default5::LoggingConfig::LoggingConfiguration as LoggingConfig,
			Default6::PerformanceConfig::PerformanceConfiguration as PerformanceConfig,
			ConfigurationAirConfiguration as AirConfig,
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

use tokio::{
	sync::{Mutex, RwLock},
	time::sleep,
};
use md5;