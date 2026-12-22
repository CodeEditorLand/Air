//! # LibraryAir::Configuration::AirConfiguration: the configuration schema
//!
//! ## Contract
//!
//! - `Struct`: the whole stored configuration: schema version, profile, and the
//!   authentication, updates, downloader, indexing, logging, performance and
//!   gRPC sections, each with its own defaults.
//! - `Default for Struct`: populates every field from the same `Default*`
//!   functions used by the serde field defaults.
//! - `MUST` keep `SchemaVersion` and `Profile` populated: serde defaults supply
//!   `"1.0.0"` and `"dev"` when absent (mechanism: `#[serde(default =
//!   "...")]`).
//!
//! ## Limits
//!
//! - This file stores and defaults values; it does not validate them.
//!   `ConfigurationManager` owns validation: `SchemaValidate` applies the
//!   generated Draft-07 schema through `Schema::Validate`, and the hand-written
//!   checks are partial: `ValidatePath` only rejects empty paths, `..`,
//!   UNC/network prefixes and null bytes; credentials, cache and index paths
//!   are checked only when their section is `Enabled`; `FileTypes` is checked
//!   only for a non-empty list with non-empty entries.
//!
//! Implementation detail: the private `Default*` functions below supply serde
//! field defaults and the `Default for Struct` initialisers; each is used only
//! by the field or section beside it and is kept there to keep defaults in one
//! place.

use serde::{Deserialize, Serialize};

// =============================================================================
// Configuration Main Structure
// =============================================================================

/// Main configuration structure; every field has a serde default.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Struct {

	/// Configuration schema version for migration tracking (default
	/// `"1.0.0"`).
	#[serde(default = "DefaultSchemaVersion")]
	pub SchemaVersion:String,

	/// Profile name (`dev`, `staging`, `prod`, `custom`; default `"dev"`).
	#[serde(default = "DefaultProfile")]
	pub Profile:String,

	/// gRPC server configuration
	pub gRPC:gRPCConfig,

	/// Authentication configuration
	pub Authentication:AuthConfig,

	/// Update configuration
	pub Updates:UpdateConfig,

	/// Download configuration
	pub Downloader:DownloadConfig,

	/// Indexing configuration
	pub Indexing:IndexingConfig,

	/// Logging configuration
	pub Logging:LoggingConfig,

	/// Performance configuration
	pub Performance:PerformanceConfig,
}

/// Returns the default schema version (`"1.0.0"`).
fn DefaultSchemaVersion() -> String { "1.0.0".to_string() }

/// Returns the default profile name (`"dev"`).
fn DefaultProfile() -> String { "dev".to_string() }

/// gRPC server configuration.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct gRPCConfig {

	/// Bind address for gRPC server
	/// Validation: Must be a valid IP:port or hostname:port combination
	/// Format: `[IPv6]`:port or IPv4:port or hostname:port
	/// Example: `"[::1]:50053"`, `"127.0.0.1:50053"`, `"localhost:50053"`
	#[serde(default = "DefaultGRPCBindAddress")]
	pub BindAddress:String,

	/// Maximum concurrent connections
	/// Validation: Range [10, 10000]
	/// Default: 100
	#[serde(default = "DefaultGRPCMaxConnections")]
	pub MaxConnections:u32,

	/// Request timeout in seconds
	/// Validation: Range [1, 3600] (1 second to 1 hour)
	/// Default: 30
	#[serde(default = "DefaultGRPCRequestTimeout")]
	pub RequestTimeoutSecs:u64,
}

/// Returns the default gRPC bind address (`"[::1]:50053"`).
fn DefaultGRPCBindAddress() -> String { "[::1]:50053".to_string() }

/// Returns the default gRPC connection limit (`100`).
fn DefaultGRPCMaxConnections() -> u32 { 100 }

/// Returns the default gRPC request timeout in seconds (`30`).
fn DefaultGRPCRequestTimeout() -> u64 { 30 }

/// Authentication configuration.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuthConfig {

	/// Enable authentication service.
	#[serde(default = "DefaultAuthEnabled")]
	pub Enabled:bool,

	/// Path to credentials storage (default `"~/.Air/credentials"`).
	/// Checked only when `Enabled`: non-empty and passed to `ValidatePath`,
	/// which rejects empty paths, `..`, UNC/network prefixes and null bytes;
	/// absolute or home-relative form is not enforced.
	#[serde(default = "DefaultAuthCredentialsPath")]
	pub CredentialsPath:String,

	/// Token expiration in hours
	/// Validation: Range [1, 8760] (1 hour to 1 year)
	/// Default: 24
	#[serde(default = "DefaultAuthTokenExpiration")]
	pub TokenExpirationHours:u32,

	/// Maximum concurrent auth sessions
	/// Validation: Range [1, 1000]
	/// Default: 10
	#[serde(default = "DefaultAuthMaxSessions")]
	pub MaxSessions:u32,
}

/// Returns the default authentication-enabled flag (`true`).
fn DefaultAuthEnabled() -> bool { true }

/// Returns the default credentials path (`"~/.Air/credentials"`).
fn DefaultAuthCredentialsPath() -> String { "~/.Air/credentials".to_string() }

/// Returns the default token expiration in hours (`24`).
fn DefaultAuthTokenExpiration() -> u32 { 24 }

/// Returns the default maximum auth sessions (`10`).
fn DefaultAuthMaxSessions() -> u32 { 10 }

/// Update configuration.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateConfig {

	/// Enable update service.
	#[serde(default = "DefaultUpdateEnabled")]
	pub Enabled:bool,

	/// Update check interval in hours (default `6`).
	/// Validation: range [1, 168] (1 hour to 1 week).
	#[serde(default = "DefaultUpdateCheckInterval")]
	pub CheckIntervalHours:u32,

	/// Update server URL (default `<https://update.editor.land>`).
	/// Checked only when `Enabled`: non-empty, `https://` prefix and a
	/// parseable URL.
	#[serde(default = "DefaultUpdateServerURL")]
	pub UpdateServerURL:String,

	/// Auto-download updates
	#[serde(default = "DefaultUpdateAutoDownload")]
	pub AutoDownload:bool,

	/// Auto-install updates
	/// Warning: Use with caution in production
	#[serde(default = "DefaultUpdateAutoInstall")]
	pub AutoInstall:bool,

	/// Update channel (default `"stable"`).
	/// Not validated by `ValidateUpdateConfig`.
	#[serde(default = "DefaultUpdateChannel")]
	pub Channel:String,
}

/// Returns the default update-enabled flag (`true`).
fn DefaultUpdateEnabled() -> bool { true }

/// Returns the default update check interval in hours (`6`).
fn DefaultUpdateCheckInterval() -> u32 { 6 }

/// Returns the default update server URL.
fn DefaultUpdateServerURL() -> String {

	"https://update.editor.land".to_string()
}

/// Returns the default auto-download flag (`true`).
fn DefaultUpdateAutoDownload() -> bool { true }

/// Returns the default auto-install flag (`false`).
fn DefaultUpdateAutoInstall() -> bool { false }

/// Returns the default update channel (`"stable"`).
fn DefaultUpdateChannel() -> String { "stable".to_string() }

/// Download configuration.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DownloadConfig {

	/// Enable download service.
	#[serde(default = "DefaultDownloadEnabled")]
	pub Enabled:bool,

	/// Maximum concurrent downloads
	/// Validation: Range [1, 50]
	/// Default: 5
	#[serde(default = "DefaultDownloadMaxConcurrent")]
	pub MaxConcurrentDownloads:u32,

	/// Download timeout in seconds
	/// Validation: Range [10, 3600] (10 seconds to 1 hour)
	/// Default: 300
	#[serde(default = "DefaultDownloadTimeout")]
	pub DownloadTimeoutSecs:u64,

	/// Maximum retry attempts
	/// Validation: Range [0, 10]
	/// Default: 3
	#[serde(default = "DefaultDownloadMaxRetries")]
	pub MaxRetries:u32,

	/// Download cache directory (default `"~/.Air/cache"`).
	/// Checked only when `Enabled`: non-empty and passed to `ValidatePath`,
	/// which rejects empty paths, `..`, UNC/network prefixes and null bytes;
	/// absolute or home-relative form is not enforced.
	#[serde(default = "DefaultDownloadCacheDir")]
	pub CacheDirectory:String,
}

/// Returns the default download-enabled flag (`true`).
fn DefaultDownloadEnabled() -> bool { true }

/// Returns the default concurrent download limit (`5`).
fn DefaultDownloadMaxConcurrent() -> u32 { 5 }

/// Returns the default download timeout in seconds (`300`).
fn DefaultDownloadTimeout() -> u64 { 300 }

/// Returns the default retry limit (`3`).
fn DefaultDownloadMaxRetries() -> u32 { 3 }

/// Returns the default cache directory (`"~/.Air/cache"`).
fn DefaultDownloadCacheDir() -> String { "~/.Air/cache".to_string() }

/// Indexing configuration.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IndexingConfig {

	/// Enable indexing service.
	#[serde(default = "DefaultIndexingEnabled")]
	pub Enabled:bool,

	/// Maximum file size to index (MB)
	/// Validation: Range [1, 1024] (1MB to 1GB)
	/// Default: 10
	#[serde(default = "DefaultIndexingMaxFileSize")]
	pub MaxFileSizeMb:u32,

	/// File types to index (default: common source-code globs).
	/// Checked only when `Enabled`: the list must be non-empty and each entry
	/// non-empty; glob syntax is not validated (an entry without `*` logs a
	/// warning).
	#[serde(default = "DefaultIndexingFileTypes")]
	pub FileTypes:Vec<String>,

	/// Index update interval in minutes (default `30`).
	/// Validation: range [1, 1440] (1 minute to 1 day).
	#[serde(default = "DefaultIndexingUpdateInterval")]
	pub UpdateIntervalMinutes:u32,

	/// Index storage directory (default `"~/.Air/index"`).
	/// Checked only when `Enabled`: non-empty and passed to `ValidatePath`,
	/// which rejects empty paths, `..`, UNC/network prefixes and null bytes;
	/// absolute or home-relative form is not enforced.
	#[serde(default = "DefaultIndexingDirectory")]
	pub IndexDirectory:String,

	/// Maximum parallel indexing operations (default `10`).
	/// Not validated by `ValidateIndexingConfig`.
	#[serde(default = "DefaultMaxParallelIndexing")]
	pub MaxParallelIndexing:u32,
}

/// Returns the default indexing-enabled flag (`true`).
fn DefaultIndexingEnabled() -> bool { true }

/// Returns the default maximum indexed file size in MB (`10`).
fn DefaultIndexingMaxFileSize() -> u32 { 10 }

/// Returns the default list of file-type globs.
fn DefaultIndexingFileTypes() -> Vec<String> {

	vec![
		"*.rs".to_string(),

		"*.ts".to_string(),

		"*.js".to_string(),

		"*.json".to_string(),

		"*.toml".to_string(),

		"*.md".to_string(),
	]
}

/// Returns the default index update interval in minutes (`30`).
fn DefaultIndexingUpdateInterval() -> u32 { 30 }

/// Returns the default index directory (`"~/.Air/index"`).
fn DefaultIndexingDirectory() -> String { "~/.Air/index".to_string() }

/// Returns the default parallel indexing limit (`10`).
fn DefaultMaxParallelIndexing() -> u32 { 10 }

/// Logging configuration.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LoggingConfig {

	/// Log level
	/// Validation: Must be one of: "trace", "debug", "info", "warn", "error"
	/// Default: "info"
	#[serde(default = "DefaultLoggingLevel")]
	pub Level:String,

	/// Log file path (default `Some("~/.Air/logs/Air.log")`).
	/// When `Some` and non-empty, passed to `ValidatePath`, which rejects
	/// empty paths, `..`, UNC/network prefixes and null bytes; `None` or an
	/// empty string is accepted.
	#[serde(default = "DefaultLoggingFilePath")]
	pub FilePath:Option<String>,

	/// Enable console logging
	#[serde(default = "DefaultLoggingConsoleEnabled")]
	pub ConsoleEnabled:bool,

	/// Maximum log file size (MB)
	/// Validation: Range [1, 1000]
	/// Default: 10
	#[serde(default = "DefaultLoggingMaxFileSize")]
	pub MaxFileSizeMb:u32,

	/// Maximum log files to keep
	/// Validation: Range [1, 50]
	/// Default: 5
	#[serde(default = "DefaultLoggingMaxFiles")]
	pub MaxFiles:u32,
}

/// Returns the default log level (`"info"`).
fn DefaultLoggingLevel() -> String { "info".to_string() }

/// Returns the default log file path.
fn DefaultLoggingFilePath() -> Option<String> {

	Some("~/.Air/logs/Air.log".to_string())
}

/// Returns the default console-logging flag (`true`).
fn DefaultLoggingConsoleEnabled() -> bool { true }

/// Returns the default maximum log file size in MB (`10`).
fn DefaultLoggingMaxFileSize() -> u32 { 10 }

/// Returns the default maximum retained log files (`5`).
fn DefaultLoggingMaxFiles() -> u32 { 5 }

/// Performance configuration.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PerformanceConfig {

	/// Memory usage limit (MB)
	/// Validation: Range [64, 16384] (64MB to 16GB)
	/// Default: 512
	#[serde(default = "DefaultPerfMemoryLimit")]
	pub MemoryLimitMb:u32,

	/// CPU usage limit (%)
	/// Validation: Range [10, 100]
	/// Default: 50
	#[serde(default = "DefaultPerfCPULimit")]
	pub CPULimitPercent:u32,

	/// Disk usage limit (MB)
	/// Validation: Range [100, 102400] (100MB to 100GB)
	/// Default: 1024
	#[serde(default = "DefaultPerfDiskLimit")]
	pub DiskLimitMb:u32,

	/// Background task interval in seconds
	/// Validation: Range [1, 3600] (1 second to 1 hour)
	/// Default: 60
	#[serde(default = "DefaultPerfTaskInterval")]
	pub BackgroundTaskIntervalSecs:u64,
}

/// Returns the default memory limit in MB (`512`).
fn DefaultPerfMemoryLimit() -> u32 { 512 }

/// Returns the default CPU limit percent (`50`).
fn DefaultPerfCPULimit() -> u32 { 50 }

/// Returns the default disk limit in MB (`1024`).
fn DefaultPerfDiskLimit() -> u32 { 1024 }

/// Returns the default background task interval in seconds (`60`).
fn DefaultPerfTaskInterval() -> u64 { 60 }

impl Default for Struct {

	fn default() -> Self {
		Self {
			Authentication:AuthConfig {
				CredentialsPath:DefaultAuthCredentialsPath(),

				Enabled:DefaultAuthEnabled(),

				MaxSessions:DefaultAuthMaxSessions(),

				TokenExpirationHours:DefaultAuthTokenExpiration(),
			},

			Downloader:DownloadConfig {
				CacheDirectory:DefaultDownloadCacheDir(),

				DownloadTimeoutSecs:DefaultDownloadTimeout(),

				Enabled:DefaultDownloadEnabled(),

				MaxConcurrentDownloads:DefaultDownloadMaxConcurrent(),

				MaxRetries:DefaultDownloadMaxRetries(),
			},

			Indexing:IndexingConfig {
				Enabled:DefaultIndexingEnabled(),

				FileTypes:DefaultIndexingFileTypes(),

				IndexDirectory:DefaultIndexingDirectory(),

				MaxFileSizeMb:DefaultIndexingMaxFileSize(),

				MaxParallelIndexing:DefaultMaxParallelIndexing(),

				UpdateIntervalMinutes:DefaultIndexingUpdateInterval(),
			},

			Logging:LoggingConfig {
				ConsoleEnabled:DefaultLoggingConsoleEnabled(),

				FilePath:DefaultLoggingFilePath(),

				Level:DefaultLoggingLevel(),

				MaxFileSizeMb:DefaultLoggingMaxFileSize(),

				MaxFiles:DefaultLoggingMaxFiles(),
			},

			Performance:PerformanceConfig {
				BackgroundTaskIntervalSecs:DefaultPerfTaskInterval(),

				CPULimitPercent:DefaultPerfCPULimit(),

				DiskLimitMb:DefaultPerfDiskLimit(),

				MemoryLimitMb:DefaultPerfMemoryLimit(),
			},

			Profile:DefaultProfile(),

			SchemaVersion:DefaultSchemaVersion(),

			Updates:UpdateConfig {
				AutoDownload:DefaultUpdateAutoDownload(),

				AutoInstall:DefaultUpdateAutoInstall(),

				Channel:DefaultUpdateChannel(),

				CheckIntervalHours:DefaultUpdateCheckInterval(),

				Enabled:DefaultUpdateEnabled(),

				UpdateServerURL:DefaultUpdateServerURL(),
			},

			gRPC:gRPCConfig {
				BindAddress:DefaultGRPCBindAddress(),

				MaxConnections:DefaultGRPCMaxConnections(),

				RequestTimeoutSecs:DefaultGRPCRequestTimeout(),
			},
		}
	}
}
