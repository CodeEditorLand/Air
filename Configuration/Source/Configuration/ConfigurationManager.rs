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
//! - `IsValidURL(<Url>) -> bool`: `url::Url::parse` succeeds; any scheme is
//!   accepted.
//! - `GetProfileDefaults(<Profile>) -> AirConfig`, `ExpandPath(<Path>) ->
//!   Result<PathBuf>`, `ComputeHash(<Config>) -> Result<String>`,
//!   `ExportToJSON`/`ImportFromJSON`, `GetEnvironmentMappings(&self) ->
//!   HashMap<String, String>`: profile presets, `~` expansion, SHA-256 of the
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

pub mod Methods;

pub mod GetProfileDefaults;

pub mod New;

pub mod ExportToJSON;

pub mod ImportFromJSON;

pub mod Load;

/// Air configuration manager: file, environment and validation lifecycle.
pub struct Struct {
	/// Path to the configuration file; `None` means the default location.
	ConfigPath:Option<PathBuf>,

	/// Directory holding timestamped backups.
	BackupDir:Option<PathBuf>,

	/// Whether an existing file is backed up before a save.
	EnableBackup:bool,

	/// Prefix for environment-variable overrides.
	EnvironmentPrefix:String,
}
