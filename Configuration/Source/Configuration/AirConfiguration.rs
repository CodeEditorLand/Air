//! # Configuration::AirConfiguration: the configuration schema
//!
//! ## What this is
//!
//! The whole stored configuration: schema version, profile, and the
//! authentication, updates, downloader, indexing, logging, performance and gRPC
//! sections, each with its own defaults.
//!
//! ## What it refuses
//!
//! - A configuration without a version: `SchemaVersion` travels with the value,
//!   so a stored configuration can be migrated rather than guessed at.
//! - A profile-less configuration: `Profile` names the profile it was built
//!   for, so a default can be traced back to the profile that supplied it.

use serde::{Deserialize, Serialize};

// =============================================================================
// Configuration Main Structure
// =============================================================================

/// Main configuration structure
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Struct {
	/// Configuration schema version for migration tracking
	#[serde(default = "DefaultSchemaVersion")]
	pub SchemaVersion:String,

	/// Profile name (dev, staging, prod, custom)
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

fn DefaultSchemaVersion() -> String { "1.0.0".to_string() }

fn DefaultProfile() -> String { "dev".to_string() }

/// gRPC server configuration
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

fn DefaultGRPCBindAddress() -> String { "[::1]:50053".to_string() }

fn DefaultGRPCMaxConnections() -> u32 { 100 }

fn DefaultGRPCRequestTimeout() -> u64 { 30 }

/// Authentication configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuthConfig {
	/// Enable authentication service
	#[serde(default = "DefaultAuthEnabled")]
	pub Enabled:bool,

	/// Path to credentials storage
	/// Validation: Must be a valid absolute or home-relative path
	/// Security: Ensures directory traversal prevention
	/// Default: "~/.Air/credentials"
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

fn DefaultAuthEnabled() -> bool { true }

fn DefaultAuthCredentialsPath() -> String {
	"~/.Air/credentials".to_string()
}

fn DefaultAuthTokenExpiration() -> u32 { 24 }

fn DefaultAuthMaxSessions() -> u32 { 10 }

/// Update configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateConfig {
	/// Enable update service
	#[serde(default = "DefaultUpdateEnabled")]
	pub Enabled:bool,

	/// Update check interval in hours
	/// Validation: Range [1, 168] (1 hour to 1 week)
	/// Default: 6
	#[serde(default = "DefaultUpdateCheckInterval")]
	pub CheckIntervalHours:u32,

	/// Update server URL
	/// Validation: Must be a valid HTTPS URL
	/// Security: HTTPS required for security
	/// Default: <https://update.editor.land>
	#[serde(default = "DefaultUpdateServerURL")]
	pub UpdateServerURL:String,

	/// Auto-download updates
	#[serde(default = "DefaultUpdateAutoDownload")]
	pub AutoDownload:bool,

	/// Auto-install updates
	/// Warning: Use with caution in production
	#[serde(default = "DefaultUpdateAutoInstall")]
	pub AutoInstall:bool,

	/// Update channel
	/// Validation: Must be one of: "stable", "insiders", "preview"
	/// Default: "stable"
	#[serde(default = "DefaultUpdateChannel")]
	pub Channel:String,
}

fn DefaultUpdateEnabled() -> bool { true }

fn DefaultUpdateCheckInterval() -> u32 { 6 }

fn DefaultUpdateServerURL() -> String {
	"https://update.editor.land".to_string()
}

fn DefaultUpdateAutoDownload() -> bool { true }

fn DefaultUpdateAutoInstall() -> bool { false }

fn DefaultUpdateChannel() -> String { "stable".to_string() }

/// Download configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DownloadConfig {
	/// Enable download service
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

	/// Download cache directory
	/// Validation: Must be a valid absolute or home-relative path
	/// Default: "~/.Air/cache"
	#[serde(default = "DefaultDownloadCacheDir")]
	pub CacheDirectory:String,
}

fn DefaultDownloadEnabled() -> bool { true }

fn DefaultDownloadMaxConcurrent() -> u32 { 5 }

fn DefaultDownloadTimeout() -> u64 { 300 }

fn DefaultDownloadMaxRetries() -> u32 { 3 }

fn DefaultDownloadCacheDir() -> String { "~/.Air/cache".to_string() }

/// Indexing configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IndexingConfig {
	/// Enable indexing service
	#[serde(default = "DefaultIndexingEnabled")]
	pub Enabled:bool,

	/// Maximum file size to index (MB)
	/// Validation: Range [1, 1024] (1MB to 1GB)
	/// Default: 10
	#[serde(default = "DefaultIndexingMaxFileSize")]
	pub MaxFileSizeMb:u32,

	/// File types to index
	/// Format: Glob patterns like "*.rs", "*.ts", etc.
	/// Validation: Each pattern must be a valid glob pattern
	/// Default: Common source code file types
	#[serde(default = "DefaultIndexingFileTypes")]
	pub FileTypes:Vec<String>,

	/// Index update interval in minutes
	/// Validation: Range [1, 1440] (1 minute to 1 day)
	/// Default: 30
	#[serde(default = "DefaultIndexingUpdateInterval")]
	pub UpdateIntervalMinutes:u32,

	/// Index storage directory
	/// Validation: Must be a valid absolute or home-relative path
	/// Default: "~/.Air/index"
	#[serde(default = "DefaultIndexingDirectory")]
	pub IndexDirectory:String,

	/// Maximum parallel indexing operations
	/// Validation: Range [1, 100] (1 to 100 concurrent operations)
	/// Default: 10
	#[serde(default = "DefaultMaxParallelIndexing")]
	pub MaxParallelIndexing:u32,
}

fn DefaultIndexingEnabled() -> bool { true }

fn DefaultIndexingMaxFileSize() -> u32 { 10 }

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

fn DefaultIndexingUpdateInterval() -> u32 { 30 }

fn DefaultIndexingDirectory() -> String { "~/.Air/index".to_string() }

fn DefaultMaxParallelIndexing() -> u32 { 10 }

/// Logging configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LoggingConfig {
	/// Log level
	/// Validation: Must be one of: "trace", "debug", "info", "warn", "error"
	/// Default: "info"
	#[serde(default = "DefaultLoggingLevel")]
	pub Level:String,

	/// Log file path
	/// Validation: Must be a valid absolute or home-relative path if provided
	/// Default: "~/.Air/logs/Air.log"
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

fn DefaultLoggingLevel() -> String { "info".to_string() }

fn DefaultLoggingFilePath() -> Option<String> {
	Some("~/.Air/logs/Air.log".to_string())
}

fn DefaultLoggingConsoleEnabled() -> bool { true }

fn DefaultLoggingMaxFileSize() -> u32 { 10 }

fn DefaultLoggingMaxFiles() -> u32 { 5 }

/// Performance configuration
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

fn DefaultPerfMemoryLimit() -> u32 { 512 }

fn DefaultPerfCPULimit() -> u32 { 50 }

fn DefaultPerfDiskLimit() -> u32 { 1024 }

fn DefaultPerfTaskInterval() -> u64 { 60 }

impl Default for Struct {
	fn default() -> Self {
		Self {
			SchemaVersion:DefaultSchemaVersion(),

			Profile:DefaultProfile(),

			gRPC:gRPCConfig {
				BindAddress:DefaultGRPCBindAddress(),

				MaxConnections:DefaultGRPCMaxConnections(),

				RequestTimeoutSecs:DefaultGRPCRequestTimeout(),
			},

			Authentication:AuthConfig {
				Enabled:DefaultAuthEnabled(),

				CredentialsPath:DefaultAuthCredentialsPath(),

				TokenExpirationHours:DefaultAuthTokenExpiration(),

				MaxSessions:DefaultAuthMaxSessions(),
			},

			Updates:UpdateConfig {
				Enabled:DefaultUpdateEnabled(),

				CheckIntervalHours:DefaultUpdateCheckInterval(),

				UpdateServerURL:DefaultUpdateServerURL(),

				AutoDownload:DefaultUpdateAutoDownload(),

				AutoInstall:DefaultUpdateAutoInstall(),

				Channel:DefaultUpdateChannel(),
			},

			Downloader:DownloadConfig {
				Enabled:DefaultDownloadEnabled(),

				MaxConcurrentDownloads:DefaultDownloadMaxConcurrent(),

				DownloadTimeoutSecs:DefaultDownloadTimeout(),

				MaxRetries:DefaultDownloadMaxRetries(),

				CacheDirectory:DefaultDownloadCacheDir(),
			},

			Indexing:IndexingConfig {
				Enabled:DefaultIndexingEnabled(),

				MaxFileSizeMb:DefaultIndexingMaxFileSize(),

				FileTypes:DefaultIndexingFileTypes(),

				UpdateIntervalMinutes:DefaultIndexingUpdateInterval(),

				IndexDirectory:DefaultIndexingDirectory(),

				MaxParallelIndexing:DefaultMaxParallelIndexing(),
			},

			Logging:LoggingConfig {
				Level:DefaultLoggingLevel(),

				FilePath:DefaultLoggingFilePath(),

				ConsoleEnabled:DefaultLoggingConsoleEnabled(),

				MaxFileSizeMb:DefaultLoggingMaxFileSize(),

				MaxFiles:DefaultLoggingMaxFiles(),
			},

			Performance:PerformanceConfig {
				MemoryLimitMb:DefaultPerfMemoryLimit(),

				CPULimitPercent:DefaultPerfCPULimit(),

				DiskLimitMb:DefaultPerfDiskLimit(),

				BackgroundTaskIntervalSecs:DefaultPerfTaskInterval(),
			},
		}
	}
}
