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
//! - `ApplyEnvironmentOverrides` reads every variable
//!   `GetEnvironmentMappings` names: `GRPC_BIND_ADDRESS`,
//!   `GRPC_MAX_CONNECTIONS`, `GRPC_REQUEST_TIMEOUT_SECS`, `AUTH_ENABLED`,
//!   `AUTH_CREDENTIALS_PATH`, `AUTH_TOKEN_EXPIRATION_HOURS`,
//!   `UPDATE_ENABLED`, `UPDATE_AUTO_DOWNLOAD`, `UPDATE_AUTO_INSTALL`,
//!   `LOGGING_LEVEL` and `LOGGING_CONSOLE_ENABLED`.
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

use crate::{AirError, DefaultConfigFile, Result, dev_log};
use super::{
	AirConfiguration::{
		AuthConfig,
		DownloadConfig,
		IndexingConfig,
		LoggingConfig,
		PerformanceConfig,
		Struct as AirConfig,
		UpdateConfig,
		gRPCConfig,
	},
	Schema::{GenerateSchema, Validate as ValidateAgainstSchema},
};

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

impl Struct {
	/// Create a manager for `ConfigPath` (or the default location when
	/// `None`), with backups enabled and prefix `AIR_`.
	///
	/// `BackupDir` is `<parent>/.ConfigBackups` when the path has a parent.
	///
	/// # Errors
	///
	/// Never returns `Err` today; the `Result` is kept for the call site.
	pub fn New(ConfigPath:Option<String>) -> Result<Self> {
		let path = ConfigPath.map(PathBuf::from);

		let BackupDir = path
			.as_ref()
			.and_then(|p| p.parent())
			.map(|parent| parent.join(".ConfigBackups"));

		Ok(Self {
			BackupDir,
			ConfigPath:path,
			EnableBackup:true,
			EnvironmentPrefix:"AIR_".to_string(),
		})
	}

	/// Create a manager with explicit backup and environment-prefix settings.
	///
	/// `BackupDir` is `<parent>/.ConfigBackups` only when `EnableBackup` is
	/// true and the path has a parent.
	///
	/// # Errors
	///
	/// Never returns `Err` today; the `Result` is kept for the call site.
	pub fn NewWithSettings(
		ConfigPath:Option<String>,

		EnableBackup:bool,

		EnvironmentPrefix:String,
	) -> Result<Self> {
		let path = ConfigPath.map(PathBuf::from);

		let BackupDir = if EnableBackup {
			path.as_ref()
				.and_then(|p| p.parent())
				.map(|parent| parent.join(".ConfigBackups"))
		} else {
			None
		};

		Ok(Self { BackupDir, ConfigPath:path, EnableBackup, EnvironmentPrefix })
	}

	/// Load configuration from the file, environment overrides and defaults.
	///
	/// Priority is: code defaults, then the configuration file when it exists,
	/// then environment variables with the configured prefix. The result is
	/// passed through `SchemaValidate` and `ValidateConfiguration`.
	///
	/// # Errors
	///
	/// Returns `AirError::Configuration` when the file cannot be read or
	/// parsed, an override cannot be parsed, or validation fails;
	/// `AirError::FileSystem` is not produced here.
	pub async fn LoadConfiguration(&self) -> Result<AirConfig> {
		// Start with default configuration
		let mut config = AirConfig::default();

		// Try to load from specified or default path
		let ConfigPath = self.GetConfigPath()?;

		if ConfigPath.exists() {
			dev_log!(
				"config",
				"Loading configuration from: {}",
				ConfigPath.display()
			);

			config = self.LoadFromFile(&ConfigPath).await?;
		} else {
			dev_log!("config", "No configuration file found, using defaults");
		}

		// Apply environment variable overrides
		self.ApplyEnvironmentOverrides(&mut config)?;

		// Schema validation
		self.SchemaValidate(&config)?;

		// Validate all configuration values
		self.ValidateConfiguration(&config)?;

		dev_log!(
			"config",
			"Configuration loaded successfully (profile: {})",
			config.Profile
		);

		Ok(config)
	}

	/// Read and parse the TOML configuration at `path`.
	///
	/// # Errors
	///
	/// Returns `AirError::Configuration` when the file cannot be read or is
	/// not valid TOML for `AirConfig`.
	async fn LoadFromFile(&self, path:&Path) -> Result<AirConfig> {
		let content = tokio::fs::read_to_string(path).await.map_err(|e| {
			AirError::Configuration(format!(
				"Failed to read config file '{}': {}",
				path.display(),
				e
			))
		})?;

		// Type validation is done by serde automatically
		dev_log!("config", "Configuration file parsed successfully");

		Ok({
			let Eliminated:AirConfig =
				toml::from_str(&content).map_err(|e| {
					AirError::Configuration(format!(
						"Failed to parse TOML config file '{}': {}",
						path.display(),
						e
					))
				})?;

			Eliminated
		})
	}

	/// Validate `config`, back up the existing file when backup is on, then
	/// write pretty TOML to a `.tmp` sibling and rename it over the config
	/// path. Parent directories are created when missing.
	///
	/// # Errors
	///
	/// Returns `AirError::Configuration` when validation or serialisation
	/// fails, and `AirError::FileSystem`-style `Configuration` errors when the
	/// backup, directory creation, temp write or rename fails.
	pub async fn SaveConfiguration(&self, config:&AirConfig) -> Result<()> {
		// Validate before saving
		self.ValidateConfiguration(config)?;

		let ConfigPath = self.GetConfigPath()?;

		// Create backup if enabled and file exists
		if self.EnableBackup && ConfigPath.exists() {
			self.BackupConfiguration(&ConfigPath).await?;
		}

		// Create parent directory if it doesn't exist
		match ConfigPath.parent() {
			Some(parent) => {
				A!(Configuration_Formatted(
					tokio::fs::create_dir_all(parent).await,
					"Failed to create config directory '{}': {}",
					parent.display()
				))?;
			},

			None => {},
		}

		// Atomic write: write to temp file, then rename
		let TempPath = ConfigPath.with_extension("tmp");

		let content = A!(Configuration(
			toml::to_string_pretty(config),
			"Failed to serialize config"
		))?;

		A!(Configuration_Formatted(
			tokio::fs::write(&TempPath, content).await,
			"Failed to write temp config file '{}': {}",
			TempPath.display()
		))?;

		// Atomic rename
		A!(Configuration_Formatted(
			tokio::fs::rename(&TempPath, &ConfigPath).await,
			"Failed to rename temp config to '{}': {}",
			ConfigPath.display()
		))?;

		dev_log!("config", "Configuration saved to: {}", ConfigPath.display());

		Ok(())
	}

	/// Validate every section of `config`: schema version, profile, gRPC,
	/// authentication, updates, downloader, indexing, logging and performance.
	///
	/// Schema validation is not part of this method; `LoadConfiguration`
	/// calls `SchemaValidate` separately.
	///
	/// # Errors
	///
	/// Returns `AirError::Configuration` naming the first failing check.
	fn ValidateConfiguration(&self, config:&AirConfig) -> Result<()> {
		// Schema version validation
		self.ValidateSchemaVersion(&config.SchemaVersion)?;

		// Profile validation
		self.ValidateProfile(&config.Profile)?;

		// gRPC configuration validation
		self.ValidategRPCConfig(&config.gRPC)?;

		// Authentication configuration validation
		self.ValidateAuthConfig(&config.Authentication)?;

		// Update configuration validation
		self.ValidateUpdateConfig(&config.Updates)?;

		// Download configuration validation
		self.ValidateDownloadConfig(&config.Downloader)?;

		// Indexing configuration validation
		self.ValidateIndexingConfig(&config.Indexing)?;

		// Logging configuration validation
		self.ValidateLoggingConfig(&config.Logging)?;

		// Performance configuration validation
		self.ValidatePerformanceConfig(&config.Performance)?;

		dev_log!("config", "All configuration validation checks passed");

		Ok(())
	}

	/// Check that `version` is three non-empty digit groups joined by `.`.
	///
	/// # Errors
	///
	/// Returns `AirError::Configuration` when `version` contains anything
	/// other than digits and dots, has a part count other than three, or has
	/// an empty part.
	fn ValidateSchemaVersion(&self, version:&str) -> Result<()> {
		A!(Guard(
			version.chars().all(|c| c.is_digit(10) || c == '.'),
			AirError::Configuration(format!(
				"Invalid schema version '{}': must be in format X.Y.Z",
				version
			))
		));

		let parts:Vec<&str> = version.split('.').collect();

		if parts.len() != 3 {
			return Err(AirError::Configuration(format!(
				"Invalid schema version '{}': must have 3 parts (X.Y.Z)",
				version
			)));
		}

		for (i, part) in parts.iter().enumerate() {
			if part.is_empty() {
				return Err(AirError::Configuration(format!(
					"Invalid schema version '{}': part {} is empty",
					version,
					i + 1
				)));
			}
		}

		Ok(())
	}

	/// Check that `profile` is one of `dev`, `staging`, `prod` or `custom`.
	///
	/// # Errors
	///
	/// Returns `AirError::Configuration` for any other value.
	fn ValidateProfile(&self, profile:&str) -> Result<()> {
		let ValidProfiles = ["dev", "staging", "prod", "custom"];

		A!(Guard(
			ValidProfiles.contains(&profile),
			AirError::Configuration(format!(
				"Invalid profile '{}': must be one of: {}",
				profile,
				ValidProfiles.join(", ")
			))
		));

		Ok(())
	}

	/// Check the gRPC section: a non-empty, well-formed bind address,
	/// `MaxConnections` in `[10, 10000]` and `RequestTimeoutSecs` in
	/// `[1, 3600]`.
	///
	/// # Errors
	///
	/// Returns `AirError::Configuration` for the first out-of-range or
	/// malformed field.
	fn ValidategRPCConfig(&self, grpc:&gRPCConfig) -> Result<()> {
		// Validate bind address
		if grpc.BindAddress.is_empty() {
			return Err(AirError::Configuration(
				"gRPC bind address cannot be empty".to_string(),
			));
		}

		// Validate address format
		A!(Guard(
			Self::IsValidAddress(&grpc.BindAddress),
			AirError::Configuration(format!(
				"Invalid gRPC bind address '{}': must be in format host:port \
				 or [IPv6]:port",
				grpc.BindAddress
			))
		));

		// Validate MaxConnections range [10, 10000]
		if grpc.MaxConnections < 10 {
			return Err(AirError::Configuration(format!(
				"gRPC MaxConnections {} is below minimum (10)",
				grpc.MaxConnections
			)));
		}

		if grpc.MaxConnections > 10000 {
			return Err(AirError::Configuration(format!(
				"gRPC MaxConnections {} exceeds maximum (10000)",
				grpc.MaxConnections
			)));
		}

		// Validate RequestTimeoutSecs range [1, 3600]
		if grpc.RequestTimeoutSecs < 1 {
			return Err(AirError::Configuration(format!(
				"gRPC RequestTimeoutSecs {} is below minimum (1 second)",
				grpc.RequestTimeoutSecs
			)));
		}

		if grpc.RequestTimeoutSecs > 3600 {
			return Err(AirError::Configuration(format!(
				"gRPC RequestTimeoutSecs {} exceeds maximum (3600 seconds = 1 \
				 hour)",
				grpc.RequestTimeoutSecs
			)));
		}

		Ok(())
	}

	/// Check the authentication section: when enabled, a non-empty credentials
	/// path that passes `ValidatePath`; `TokenExpirationHours` in `[1, 8760]`
	/// and `MaxSessions` in `[1, 1000]`.
	///
	/// # Errors
	///
	/// Returns `AirError::Configuration` for the first failing check.
	fn ValidateAuthConfig(&self, auth:&AuthConfig) -> Result<()> {
		// If authentication is enabled, validate credentials path
		if auth.Enabled {
			if auth.CredentialsPath.is_empty() {
				return Err(AirError::Configuration(
					"Authentication credentials path cannot be empty when \
					 authentication is enabled"
						.to_string(),
				));
			}

			// Validate path for security (prevent directory traversal)
			self.ValidatePath(&auth.CredentialsPath)?;
		}

		// Validate TokenExpirationHours range [1, 8760]
		if auth.TokenExpirationHours < 1 {
			return Err(AirError::Configuration(format!(
				"Token expiration hours {} is below minimum (1 hour)",
				auth.TokenExpirationHours
			)));
		}

		if auth.TokenExpirationHours > 8760 {
			return Err(AirError::Configuration(format!(
				"Token expiration hours {} exceeds maximum (8760 hours = 1 \
				 year)",
				auth.TokenExpirationHours
			)));
		}

		// Validate MaxSessions range [1, 1000]
		if auth.MaxSessions < 1 {
			return Err(AirError::Configuration(format!(
				"Max sessions {} is below minimum (1)",
				auth.MaxSessions
			)));
		}

		if auth.MaxSessions > 1000 {
			return Err(AirError::Configuration(format!(
				"Max sessions {} exceeds maximum (1000)",
				auth.MaxSessions
			)));
		}

		Ok(())
	}

	/// Check the updates section: when enabled, a non-empty `UpdateServerURL`
	/// starting with `https://` and passing `IsValidURL`; `CheckIntervalHours`
	/// in `[1, 168]`.
	///
	/// # Errors
	///
	/// Returns `AirError::Configuration` for the first failing check.
	fn ValidateUpdateConfig(&self, updates:&UpdateConfig) -> Result<()> {
		if updates.Enabled {
			// Validate update server URL
			if updates.UpdateServerURL.is_empty() {
				return Err(AirError::Configuration(
					"Update server URL cannot be empty when updates are \
					 enabled"
						.to_string(),
				));
			}

			// Must be HTTPS for security
			A!(Guard(
				updates.UpdateServerURL.starts_with("https://"),
				AirError::Configuration(format!(
					"Update server URL must use HTTPS, got: {}",
					updates.UpdateServerURL
				))
			));

			// Validate URL format
			A!(Guard(
				Self::IsValidURL(&updates.UpdateServerURL),
				AirError::Configuration(format!(
					"Invalid update server URL '{}'",
					updates.UpdateServerURL
				))
			));
		}

		// Validate CheckIntervalHours range [1, 168]
		if updates.CheckIntervalHours < 1 {
			return Err(AirError::Configuration(format!(
				"Update check interval {} hours is below minimum (1 hour)",
				updates.CheckIntervalHours
			)));
		}

		if updates.CheckIntervalHours > 168 {
			return Err(AirError::Configuration(format!(
				"Update check interval {} hours exceeds maximum (168 hours = \
				 1 week)",
				updates.CheckIntervalHours
			)));
		}

		Ok(())
	}

	/// Check the downloader section: when enabled, a non-empty cache directory
	/// that passes `ValidatePath`; `MaxConcurrentDownloads` in `[1, 50]`,
	/// `DownloadTimeoutSecs` in `[10, 3600]` and `MaxRetries` at most 10.
	///
	/// # Errors
	///
	/// Returns `AirError::Configuration` for the first failing check.
	fn ValidateDownloadConfig(&self, downloader:&DownloadConfig) -> Result<()> {
		if downloader.Enabled {
			if downloader.CacheDirectory.is_empty() {
				return Err(AirError::Configuration(
					"Download cache directory cannot be empty when downloader \
					 is enabled"
						.to_string(),
				));
			}

			// Validate path for security
			self.ValidatePath(&downloader.CacheDirectory)?;
		}

		// Validate MaxConcurrentDownloads range [1, 50]
		if downloader.MaxConcurrentDownloads < 1 {
			return Err(AirError::Configuration(format!(
				"Max concurrent downloads {} is below minimum (1)",
				downloader.MaxConcurrentDownloads
			)));
		}

		if downloader.MaxConcurrentDownloads > 50 {
			return Err(AirError::Configuration(format!(
				"Max concurrent downloads {} exceeds maximum (50)",
				downloader.MaxConcurrentDownloads
			)));
		}

		// Validate DownloadTimeoutSecs range [10, 3600]
		if downloader.DownloadTimeoutSecs < 10 {
			return Err(AirError::Configuration(format!(
				"Download timeout {} seconds is below minimum (10 seconds)",
				downloader.DownloadTimeoutSecs
			)));
		}

		if downloader.DownloadTimeoutSecs > 3600 {
			return Err(AirError::Configuration(format!(
				"Download timeout {} seconds exceeds maximum (3600 seconds = \
				 1 hour)",
				downloader.DownloadTimeoutSecs
			)));
		}

		// Validate MaxRetries range [0, 10]
		if downloader.MaxRetries > 10 {
			return Err(AirError::Configuration(format!(
				"Max retries {} exceeds maximum (10)",
				downloader.MaxRetries
			)));
		}

		Ok(())
	}

	/// Check the indexing section: when enabled, a non-empty index directory
	/// that passes `ValidatePath`, and a non-empty `FileTypes` list with no
	/// empty pattern; `MaxFileSizeMb` in `[1, 1024]` and
	/// `UpdateIntervalMinutes` in `[1, 1440]`.
	///
	/// A file-type pattern without `*` is logged as a warning, not refused.
	///
	/// # Errors
	///
	/// Returns `AirError::Configuration` for the first failing check.
	fn ValidateIndexingConfig(&self, indexing:&IndexingConfig) -> Result<()> {
		if indexing.Enabled {
			if indexing.IndexDirectory.is_empty() {
				return Err(AirError::Configuration(
					"Index directory cannot be empty when indexing is enabled"
						.to_string(),
				));
			}

			// Validate path for security
			self.ValidatePath(&indexing.IndexDirectory)?;

			// Validate FileTypes is not empty
			if indexing.FileTypes.is_empty() {
				return Err(AirError::Configuration(
					"File types to index cannot be empty when indexing is \
					 enabled"
						.to_string(),
				));
			}

			// Validate each file type pattern
			for FileType in &indexing.FileTypes {
				if FileType.is_empty() {
					return Err(AirError::Configuration(
						"File type pattern cannot be empty".to_string(),
					));
				}

				if !FileType.contains('*') {
					dev_log!(
						"config",
						"warn: File type pattern '{}' does not contain \
						 wildcards, may not match as expected",
						FileType
					);
				}
			}
		}

		// Validate MaxFileSizeMb range [1, 1024]
		if indexing.MaxFileSizeMb < 1 {
			return Err(AirError::Configuration(format!(
				"Max file size {} MB is below minimum (1 MB)",
				indexing.MaxFileSizeMb
			)));
		}

		if indexing.MaxFileSizeMb > 1024 {
			return Err(AirError::Configuration(format!(
				"Max file size {} MB exceeds maximum (1024 MB = 1 GB)",
				indexing.MaxFileSizeMb
			)));
		}

		// Validate UpdateIntervalMinutes range [1, 1440]
		if indexing.UpdateIntervalMinutes < 1 {
			return Err(AirError::Configuration(format!(
				"Index update interval {} minutes is below minimum (1 minute)",
				indexing.UpdateIntervalMinutes
			)));
		}

		if indexing.UpdateIntervalMinutes > 1440 {
			return Err(AirError::Configuration(format!(
				"Index update interval {} minutes exceeds maximum (1440 \
				 minutes = 1 day)",
				indexing.UpdateIntervalMinutes
			)));
		}

		Ok(())
	}

	/// Check the logging section: `Level` in `trace|debug|info|warn|error`, a
	/// non-empty `FilePath` that passes `ValidatePath`, `MaxFileSizeMb` in
	/// `[1, 1000]` and `MaxFiles` in `[1, 50]`.
	///
	/// # Errors
	///
	/// Returns `AirError::Configuration` for the first failing check.
	fn ValidateLoggingConfig(&self, logging:&LoggingConfig) -> Result<()> {
		// Validate log level
		let ValidLevels = ["trace", "debug", "info", "warn", "error"];

		A!(Guard(
			ValidLevels.contains(&logging.Level.as_str()),
			AirError::Configuration(format!(
				"Invalid log level '{}': must be one of: {}",
				logging.Level,
				ValidLevels.join(", ")
			))
		));

		// Validate file path if provided
		match logging.FilePath {
			Some(ref FilePath) => {
				if !FilePath.is_empty() {
					self.ValidatePath(FilePath)?;
				}
			},

			None => {},
		}

		// Validate MaxFileSizeMb range [1, 1000]
		if logging.MaxFileSizeMb < 1 {
			return Err(AirError::Configuration(format!(
				"Max log file size {} MB is below minimum (1 MB)",
				logging.MaxFileSizeMb
			)));
		}

		if logging.MaxFileSizeMb > 1000 {
			return Err(AirError::Configuration(format!(
				"Max log file size {} MB exceeds maximum (1000 MB = 1 GB)",
				logging.MaxFileSizeMb
			)));
		}

		// Validate MaxFiles range [1, 50]
		if logging.MaxFiles < 1 {
			return Err(AirError::Configuration(format!(
				"Max log files {} is below minimum (1)",
				logging.MaxFiles
			)));
		}

		if logging.MaxFiles > 50 {
			return Err(AirError::Configuration(format!(
				"Max log files {} exceeds maximum (50)",
				logging.MaxFiles
			)));
		}

		Ok(())
	}

	/// Check the performance section: `MemoryLimitMb` in `[64, 16384]`,
	/// `CPULimitPercent` in `[10, 100]`, `DiskLimitMb` in `[100, 102400]` and
	/// `BackgroundTaskIntervalSecs` in `[1, 3600]`.
	///
	/// # Errors
	///
	/// Returns `AirError::Configuration` for the first out-of-range field.
	fn ValidatePerformanceConfig(
		&self,

		performance:&PerformanceConfig,
	) -> Result<()> {
		// Validate MemoryLimitMb range [64, 16384]
		if performance.MemoryLimitMb < 64 {
			return Err(AirError::Configuration(format!(
				"Memory limit {} MB is below minimum (64 MB)",
				performance.MemoryLimitMb
			)));
		}

		if performance.MemoryLimitMb > 16384 {
			return Err(AirError::Configuration(format!(
				"Memory limit {} MB exceeds maximum (16384 MB = 16 GB)",
				performance.MemoryLimitMb
			)));
		}

		// Validate CPULimitPercent range [10, 100]
		if performance.CPULimitPercent < 10 {
			return Err(AirError::Configuration(format!(
				"CPU limit {}% is below minimum (10%)",
				performance.CPULimitPercent
			)));
		}

		if performance.CPULimitPercent > 100 {
			return Err(AirError::Configuration(format!(
				"CPU limit {}% exceeds maximum (100%)",
				performance.CPULimitPercent
			)));
		}

		// Validate DiskLimitMb range [100, 102400]
		if performance.DiskLimitMb < 100 {
			return Err(AirError::Configuration(format!(
				"Disk limit {} MB is below minimum (100 MB)",
				performance.DiskLimitMb
			)));
		}

		if performance.DiskLimitMb > 102400 {
			return Err(AirError::Configuration(format!(
				"Disk limit {} MB exceeds maximum (102400 MB = 100 GB)",
				performance.DiskLimitMb
			)));
		}

		// Validate BackgroundTaskIntervalSecs range [1, 3600]
		if performance.BackgroundTaskIntervalSecs < 1 {
			return Err(AirError::Configuration(format!(
				"Background task interval {} seconds is below minimum (1 \
				 second)",
				performance.BackgroundTaskIntervalSecs
			)));
		}

		if performance.BackgroundTaskIntervalSecs > 3600 {
			return Err(AirError::Configuration(format!(
				"Background task interval {} seconds exceeds maximum (3600 \
				 seconds = 1 hour)",
				performance.BackgroundTaskIntervalSecs
			)));
		}

		Ok(())
	}

	/// Reject a path that is empty, contains `..`, starts with `\\` or `//`,
	/// or contains a NUL byte.
	///
	/// # Errors
	///
	/// Returns `AirError::Configuration` naming the rejected form. Does not
	/// expand `~`, check existence or require an absolute path.
	pub fn ValidatePath(&self, path:&str) -> Result<()> {
		if path.is_empty() {
			return Err(AirError::Configuration(
				"Path cannot be empty".to_string(),
			));
		}

		// Check for path traversal attempts
		if path.contains("..") {
			return Err(AirError::Configuration(format!(
				"Path '{}' contains '..' which is not allowed for security \
				 reasons",
				path
			)));
		}

		// Reject UNC/network path prefixes.
		if path.starts_with("\\\\") || path.starts_with("//") {
			return Err(AirError::Configuration(format!(
				"Path '{}' uses UNC/network path format which may not be \
				 supported",
				path
			)));
		}

		// Validate that the path doesn't contain null bytes
		if path.contains('\0') {
			return Err(AirError::Configuration(
				"Path contains null bytes which is not allowed".to_string(),
			));
		}

		Ok(())
	}

	/// Check whether `addr` looks like `host:port` or `[IPv6]:port`.
	///
	/// The `host:port` form requires exactly one colon and a non-zero `u16`
	/// port; the bracketed form only checks that the string starts with `[`
	/// and contains `]:`, so its port is not validated.
	pub fn IsValidAddress(addr:&str) -> bool {
		// Check for IPv6 format: [IPv6]:port
		if addr.starts_with('[') && addr.contains("]:") {
			return true;
		}

		// Check for IPv4 or hostname format: host:port
		if addr.contains(':') {
			let parts:Vec<&str> = addr.split(':').collect();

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

	/// Check that `url` parses with `url::Url`; any scheme is accepted, so
	/// the HTTPS requirement is left to the callers that need it.
	pub fn IsValidURL(url:&str) -> bool { url::Url::parse(url).is_ok() }

	/// Serialise `config` to JSON, check that the result is an object and
	/// validate it against the generated Draft-07 schema.
	///
	/// # Errors
	///
	/// Returns `AirError::Configuration` when serialisation fails, the
	/// result is not a JSON object, or schema validation reports a
	/// violation (the violations are joined into the message).
	pub(crate) fn SchemaValidate(&self, config:&AirConfig) -> Result<()> {
		let Schema = GenerateSchema();

		// Convert config to JSON for validation
		let ConfigJSON = serde_json::to_value(config).map_err(|e| {
			AirError::Configuration(format!(
				"Failed to serialize config for schema validation: {}",
				e
			))
		})?;

		// Validate the serialised configuration against the generated schema.
		A!(Guard(
			ConfigJSON.is_object(),
			AirError::Configuration(
				"Configuration must be an object".to_string()
			)
		));

		if let Err(Violations) = ValidateAgainstSchema(&Schema, &ConfigJSON) {
			return Err(AirError::Configuration(format!(
				"Configuration failed schema validation: {}",
				Violations.join("; ")
			)));
		}

		dev_log!("config", "Schema validation passed");

		Ok(())
	}

	/// Apply environment overrides to `config` for the eleven variables
	/// `GetEnvironmentMappings` names: `GRPC_BIND_ADDRESS`,
	/// `GRPC_MAX_CONNECTIONS`, `GRPC_REQUEST_TIMEOUT_SECS`, `AUTH_ENABLED`,
	/// `AUTH_CREDENTIALS_PATH`, `AUTH_TOKEN_EXPIRATION_HOURS`,
	/// `UPDATE_ENABLED`, `UPDATE_AUTO_DOWNLOAD`, `UPDATE_AUTO_INSTALL`,
	/// `LOGGING_LEVEL` and `LOGGING_CONSOLE_ENABLED`, each prefixed with
	/// `EnvironmentPrefix` (for example `AIR_GRPC_BIND_ADDRESS` for
	/// `grpc.bind_address`).
	///
	/// `LOGGING_LEVEL` is lower-cased before it is stored.
	///
	/// # Errors
	///
	/// Returns `AirError::Configuration` when a boolean or integer override
	/// fails to parse.
	pub(crate) fn ApplyEnvironmentOverrides(
		&self,
		config:&mut AirConfig,
	) -> Result<()> {
		let mut override_count = 0;

		// gRPC overrides
		match env::var(&format!("{}GRPC_BIND_ADDRESS", self.EnvironmentPrefix))
		{
			Ok(val) => {
				config.gRPC.BindAddress = val;

				override_count += 1;
			},

			Err(_) => {},
		}

		match env::var(&format!(
			"{}GRPC_MAX_CONNECTIONS",
			self.EnvironmentPrefix
		)) {
			Ok(val) => {
				config.gRPC.MaxConnections = val.parse().map_err(|e| {
					AirError::Configuration(format!(
						"Invalid GRPC_MAX_CONNECTIONS value: {}",
						e
					))
				})?;

				override_count += 1;
			},

			Err(_) => {},
		}

		match env::var(&format!(
			"{}GRPC_REQUEST_TIMEOUT_SECS",
			self.EnvironmentPrefix
		)) {
			Ok(val) => {
				config.gRPC.RequestTimeoutSecs = val.parse().map_err(|e| {
					AirError::Configuration(format!(
						"Invalid GRPC_REQUEST_TIMEOUT_SECS value: {}",
						e
					))
				})?;

				override_count += 1;
			},

			Err(_) => {},
		}

		// Authentication overrides
		match env::var(&format!("{}AUTH_ENABLED", self.EnvironmentPrefix)) {
			Ok(val) => {
				config.Authentication.Enabled = val.parse().map_err(|e| {
					AirError::Configuration(format!(
						"Invalid AUTH_ENABLED value: {}",
						e
					))
				})?;

				override_count += 1;
			},

			Err(_) => {},
		}

		match env::var(&format!(
			"{}AUTH_CREDENTIALS_PATH",
			self.EnvironmentPrefix
		)) {
			Ok(val) => {
				config.Authentication.CredentialsPath = val;

				override_count += 1;
			},

			Err(_) => {},
		}

		match env::var(&format!(
			"{}AUTH_TOKEN_EXPIRATION_HOURS",
			self.EnvironmentPrefix
		)) {
			Ok(val) => {
				config.Authentication.TokenExpirationHours =
					val.parse().map_err(|e| {
						AirError::Configuration(format!(
							"Invalid AUTH_TOKEN_EXPIRATION_HOURS value: {}",
							e
						))
					})?;

				override_count += 1;
			},

			Err(_) => {},
		}

		// Update overrides
		match env::var(&format!("{}UPDATE_ENABLED", self.EnvironmentPrefix)) {
			Ok(val) => {
				config.Updates.Enabled = val.parse().map_err(|e| {
					AirError::Configuration(format!(
						"Invalid UPDATE_ENABLED value: {}",
						e
					))
				})?;

				override_count += 1;
			},

			Err(_) => {},
		}

		match env::var(&format!(
			"{}UPDATE_AUTO_DOWNLOAD",
			self.EnvironmentPrefix
		)) {
			Ok(val) => {
				config.Updates.AutoDownload = val.parse().map_err(|e| {
					AirError::Configuration(format!(
						"Invalid UPDATE_AUTO_DOWNLOAD value: {}",
						e
					))
				})?;

				override_count += 1;
			},

			Err(_) => {},
		}

		match env::var(&format!(
			"{}UPDATE_AUTO_INSTALL",
			self.EnvironmentPrefix
		)) {
			Ok(val) => {
				config.Updates.AutoInstall = val.parse().map_err(|e| {
					AirError::Configuration(format!(
						"Invalid UPDATE_AUTO_INSTALL value: {}",
						e
					))
				})?;

				override_count += 1;
			},

			Err(_) => {},
		}

		// Logging overrides
		match env::var(&format!("{}LOGGING_LEVEL", self.EnvironmentPrefix)) {
			Ok(val) => {
				config.Logging.Level = val.to_lowercase();

				override_count += 1;
			},

			Err(_) => {},
		}

		match env::var(&format!(
			"{}LOGGING_CONSOLE_ENABLED",
			self.EnvironmentPrefix
		)) {
			Ok(val) => {
				config.Logging.ConsoleEnabled =
					val.parse().map_err(|e| {
						AirError::Configuration(format!(
							"Invalid LOGGING_CONSOLE_ENABLED value: {}",
							e
						))
					})?;

				override_count += 1;
			},

			Err(_) => {},
		}

		if override_count > 0 {
			dev_log!(
				"config",
				"Applied {} environment variable override(s)",
				override_count
			);
		}

		Ok(())
	}

	/// Copy `config_path` into the backup directory as
	/// `<stem>_config_<YYYYMMDD_HHMMSS>.toml.bak`.
	///
	/// # Errors
	///
	/// Returns `AirError::Configuration` when `BackupDir` is `None` or the
	/// directory creation or copy fails.
	async fn BackupConfiguration(&self, config_path:&Path) -> Result<()> {
		let backup_dir = self.BackupDir.as_ref().ok_or_else(|| {
			AirError::Configuration(
				"Backup directory not configured".to_string(),
			)
		})?;

		// Create backup directory if it doesn't exist
		tokio::fs::create_dir_all(backup_dir).await.map_err(|e| {
			AirError::Configuration(format!(
				"Failed to create backup directory '{}': {}",
				backup_dir.display(),
				e
			))
		})?;

		// Generate backup filename with timestamp
		let timestamp = chrono::Utc::now().format("%Y%m%d_%H%M%S");

		let backup_filename = format!(
			"{}_config_{}.toml.bak",
			config_path
				.file_stem()
				.and_then(|s| s.to_str())
				.unwrap_or("config"),
			timestamp
		);

		let backup_path = backup_dir.join(&backup_filename);

		// Copy current config to backup
		tokio::fs::copy(config_path, &backup_path).await.map_err(|e| {
			AirError::Configuration(format!(
				"Failed to create backup '{}': {}",
				backup_path.display(),
				e
			))
		})?;

		dev_log!(
			"config",
			"Configuration backed up to: {}",
			backup_path.display()
		);

		Ok(())
	}

	/// Copy the most recently modified entry in the backup directory over the
	/// configuration path and return that backup's path.
	///
	/// # Errors
	///
	/// Returns `AirError::Configuration` when the backup directory is not
	/// configured, cannot be read, contains no entries, or the copy fails.
	pub async fn RollbackConfiguration(&self) -> Result<PathBuf> {
		let config_path = self.GetConfigPath()?;

		let backup_dir = self.BackupDir.as_ref().ok_or_else(|| {
			AirError::Configuration(
				"Backup directory not configured".to_string(),
			)
		})?;

		// Find the most recent backup
		let mut backups =
			tokio::fs::read_dir(backup_dir).await.map_err(|e| {
				AirError::Configuration(format!(
					"Failed to read backup directory '{}': {}",
					backup_dir.display(),
					e
				))
			})?;

		let mut most_recent:Option<(
			tokio::fs::DirEntry,
			std::time::SystemTime,
		)> = None;

		while let Some(entry) = backups.next_entry().await.map_err(|e| {
			AirError::Configuration(format!(
				"Failed to read backup entry: {}",
				e
			))
		})? {
			let metadata = entry.metadata().await.map_err(|e| {
				AirError::Configuration(format!(
					"Failed to get metadata: {}",
					e
				))
			})?;

			match metadata.modified() {
				Ok(modified) => {
					let Replace = match &most_recent {
						None => true,

						Some((_, Current)) => modified > *Current,
					};

					if Replace {
						most_recent = Some((entry, modified));
					}
				},

				Err(_) => {},
			}
		}

		let (backup_entry, _) = most_recent.ok_or_else(|| {
			AirError::Configuration("No backup files found".to_string())
		})?;

		let backup_path = backup_entry.path();

		// Restore from backup
		tokio::fs::copy(&backup_path, &config_path).await.map_err(|e| {
			AirError::Configuration(format!(
				"Failed to restore from backup '{}': {}",
				backup_path.display(),
				e
			))
		})?;

		dev_log!(
			"config",
			"Configuration rolled back from: {}",
			backup_path.display()
		);

		Ok(backup_path)
	}

	/// Return the configured path, or the default path when none was set.
	///
	/// # Errors
	///
	/// Returns `AirError::Configuration` when the default path cannot be
	/// resolved (`GetDefaultConfigPath`).
	fn GetConfigPath(&self) -> Result<PathBuf> {
		match self.ConfigPath {
			Some(ref path) => Ok(path.clone()),

			None => Self::GetDefaultConfigPath(),
		}
	}

	/// Return the configuration path this manager reads and writes: the
	/// explicit path when one was set, else `<config_dir>/Air/Air.toml`.
	///
	/// # Errors
	///
	/// Returns `AirError::Configuration` when the default path cannot be
	/// resolved.
	pub fn ConfigPath(&self) -> Result<PathBuf> { self.GetConfigPath() }

	/// Return `<config_dir>/Air/Air.toml` from `dirs::config_dir()` and
	/// `DefaultConfigFile`.
	///
	/// # Errors
	///
	/// Returns `AirError::Configuration` when the config directory cannot be
	/// determined.
	fn GetDefaultConfigPath() -> Result<PathBuf> {
		let config_dir = dirs::config_dir().ok_or_else(|| {
			AirError::Configuration(
				"Cannot determine config directory".to_string(),
			)
		})?;

		Ok(config_dir.join("Air").join(DefaultConfigFile))
	}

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

	/// Expand a leading `~` against the home directory and return the path.
	/// Any other path is returned unchanged; no environment variables or
	/// canonicalisation are applied.
	///
	/// # Errors
	///
	/// Returns `AirError::Configuration` when `path` is empty or the home
	/// directory cannot be determined.
	pub fn ExpandPath(path:&str) -> Result<PathBuf> {
		if path.is_empty() {
			return Err(AirError::Configuration(
				"Cannot expand empty path".to_string(),
			));
		}

		if path.starts_with('~') {
			let home = dirs::home_dir().ok_or_else(|| {
				AirError::Configuration(
					"Cannot determine home directory".to_string(),
				)
			})?;

			// Remove ~
			let rest = &path[1..];

			if rest.starts_with('/') || rest.starts_with('\\') {
				Ok(home.join(&rest[1..]))
			} else {
				Ok(home.join(rest))
			}
		} else {
			Ok(PathBuf::from(path))
		}
	}

	/// Return the lowercase hex SHA-256 of the pretty TOML serialisation of
	/// `config`.
	///
	/// # Errors
	///
	/// Returns `AirError::Configuration` when `config` cannot be serialised.
	pub fn ComputeHash(config:&AirConfig) -> Result<String> {
		let config_str = toml::to_string_pretty(config).map_err(|e| {
			AirError::Configuration(format!(
				"Failed to serialize config: {}",
				e
			))
		})?;

		let mut hasher = sha2::Sha256::new();

		hasher.update(config_str.as_bytes());

		Ok(hex::encode(hasher.finalize()))
	}

	/// Serialise `config` to pretty JSON.
	///
	/// # Errors
	///
	/// Returns `AirError::Configuration` when serialisation fails.
	pub fn ExportToJSON(config:&AirConfig) -> Result<String> {
		serde_json::to_string_pretty(config).map_err(|e| {
			AirError::Configuration(format!("Failed to export to JSON: {}", e))
		})
	}

	/// Deserialise `json_str` into a configuration, then validate it with
	/// `SchemaValidate` and `ValidateConfiguration`.
	///
	/// # Errors
	///
	/// Returns `AirError::Configuration` when `json_str` is not valid JSON for
	/// `AirConfig` or when validation fails.
	pub fn ImportFromJSON(json_str:&str) -> Result<AirConfig> {
		let config:AirConfig = serde_json::from_str(json_str).map_err(|e| {
			AirError::Configuration(format!(
				"Failed to import from JSON: {}",
				e
			))
		})?;

		let manager = Self::New(None)?;

		manager.SchemaValidate(&config)?;

		manager.ValidateConfiguration(&config)?;

		Ok(config)
	}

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

// =============================================================================
// Free-function wrappers
// =============================================================================

/// Free-function wrapper for `Struct::GetProfileDefaults`.
pub fn GetProfileDefaults(profile:&str) -> AirConfig {
	Struct::GetProfileDefaults(profile)
}

/// Free-function wrapper for `Struct::New`.
///
/// # Errors
///
/// Propagates `Struct::New`'s `Result`; never `Err` today.
pub fn New(ConfigPath:Option<String>) -> Result<Struct> {
	Struct::New(ConfigPath)
}

/// Free-function wrapper for `Struct::ExportToJSON`.
///
/// # Errors
///
/// Propagates `Struct::ExportToJSON`'s `Result`.
pub fn ExportToJSON(config:&AirConfig) -> Result<String> {
	Struct::ExportToJSON(config)
}

/// Free-function wrapper for `Struct::ImportFromJSON`.
///
/// # Errors
///
/// Propagates `Struct::ImportFromJSON`'s `Result`.
pub fn ImportFromJSON(json_str:&str) -> Result<AirConfig> {
	Struct::ImportFromJSON(json_str)
}

/// Load the configuration at `config_path` by creating a temporary manager
/// and a temporary Tokio runtime and blocking on `LoadConfiguration`.
///
/// # Errors
///
/// Returns `AirError::Configuration` when the runtime cannot be created or
/// loading fails.
///
/// # Panics
///
/// Panics when called from inside an existing Tokio runtime, because
/// `Runtime::block_on` cannot start a runtime there.
pub fn load(config_path:&std::path::Path) -> Result<AirConfig> {
	// Create a temporary manager to load from the given path
	let path_str = config_path.to_str().map(|s| s.to_string());

	let manager = Struct::New(path_str)?;

	let rt = tokio::runtime::Runtime::new().map_err(|e| {
		AirError::Configuration(format!(
			"Failed to create tokio runtime: {}",
			e
		))
	})?;

	rt.block_on(manager.LoadConfiguration())
}
