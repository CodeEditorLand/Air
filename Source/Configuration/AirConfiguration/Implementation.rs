//! # AirConfiguration::Implementation: the defaults and their helpers
//!
//! ## What this is
//!
//! The `Default` impls for the configuration sections together with the private
//! helper functions they call.
//!
//! ## What it refuses
//!
//! - A default that is not written here: every default value is produced by
//!   these functions, so a section cannot acquire a default from somewhere
//!   else.
//!
//! Implementation detail: these helpers are private to this module and are
//! read only by the `Default` impls below them.

use serde::{Deserialize, Serialize};

use crate::Configuration::AirConfiguration::Struct::Struct;

fn default_schema_version() -> String { "1.0.0".to_string() }

fn default_profile() -> String { "dev".to_string() }

fn default_grpc_bind_address() -> String { "[::1]:50053".to_string() }

fn default_grpc_max_connections() -> u32 { 100 }

fn default_grpc_request_timeout() -> u64 { 30 }

fn default_auth_enabled() -> bool { true }

fn default_auth_credentials_path() -> String {
	"~/.Air/credentials".to_string()
}

fn default_auth_token_expiration() -> u32 { 24 }

fn default_auth_max_sessions() -> u32 { 10 }

fn default_update_enabled() -> bool { true }

fn default_update_check_interval() -> u32 { 6 }

fn default_update_server_url() -> String {
	"https://update.editor.land".to_string()
}

fn default_update_auto_download() -> bool { true }

fn default_update_auto_install() -> bool { false }

fn default_update_channel() -> String { "stable".to_string() }

fn default_download_enabled() -> bool { true }

fn default_download_max_concurrent() -> u32 { 5 }

fn default_download_timeout() -> u64 { 300 }

fn default_download_max_retries() -> u32 { 3 }

fn default_download_cache_dir() -> String { "~/.Air/cache".to_string() }

fn default_indexing_enabled() -> bool { true }

fn default_indexing_max_file_size() -> u32 { 10 }

fn default_indexing_file_types() -> Vec<String> {
	vec![
		"*.rs".to_string(),
		"*.ts".to_string(),
		"*.js".to_string(),
		"*.json".to_string(),
		"*.toml".to_string(),
		"*.md".to_string(),
	]
}

fn default_indexing_update_interval() -> u32 { 30 }

fn default_indexing_directory() -> String { "~/.Air/index".to_string() }

fn default_max_parallel_indexing() -> u32 { 10 }

fn default_logging_level() -> String { "info".to_string() }

fn default_logging_file_path() -> Option<String> {
	Some("~/.Air/logs/Air.log".to_string())
}

fn default_logging_console_enabled() -> bool { true }

fn default_logging_max_file_size() -> u32 { 10 }

fn default_logging_max_files() -> u32 { 5 }

fn default_perf_memory_limit() -> u32 { 512 }

fn default_perf_cpu_limit() -> u32 { 50 }

fn default_perf_disk_limit() -> u32 { 1024 }

fn default_perf_task_interval() -> u64 { 60 }

impl Default for Struct {
	fn default() -> Self {
		Self {
			SchemaVersion:default_schema_version(),

			Profile:default_profile(),

			gRPC:GrpcConfig {
				BindAddress:default_grpc_bind_address(),

				MaxConnections:default_grpc_max_connections(),

				RequestTimeoutSecs:default_grpc_request_timeout(),
			},

			Authentication:AuthConfig {
				Enabled:default_auth_enabled(),

				CredentialsPath:default_auth_credentials_path(),

				TokenExpirationHours:default_auth_token_expiration(),

				MaxSessions:default_auth_max_sessions(),
			},

			Updates:UpdateConfig {
				Enabled:default_update_enabled(),

				CheckIntervalHours:default_update_check_interval(),

				UpdateServerURL:default_update_server_url(),

				AutoDownload:default_update_auto_download(),

				AutoInstall:default_update_auto_install(),

				Channel:default_update_channel(),
			},

			Downloader:DownloadConfig {
				Enabled:default_download_enabled(),

				MaxConcurrentDownloads:default_download_max_concurrent(),

				DownloadTimeoutSecs:default_download_timeout(),

				MaxRetries:default_download_max_retries(),

				CacheDirectory:default_download_cache_dir(),
			},

			Indexing:IndexingConfig {
				Enabled:default_indexing_enabled(),

				MaxFileSizeMb:default_indexing_max_file_size(),

				FileTypes:default_indexing_file_types(),

				UpdateIntervalMinutes:default_indexing_update_interval(),

				IndexDirectory:default_indexing_directory(),

				MaxParallelIndexing:default_max_parallel_indexing(),
			},

			Logging:LoggingConfig {
				Level:default_logging_level(),

				FilePath:default_logging_file_path(),

				ConsoleEnabled:default_logging_console_enabled(),

				MaxFileSizeMb:default_logging_max_file_size(),

				MaxFiles:default_logging_max_files(),
			},

			Performance:PerformanceConfig {
				MemoryLimitMb:default_perf_memory_limit(),

				CPULimitPercent:default_perf_cpu_limit(),

				DiskLimitMb:default_perf_disk_limit(),

				BackgroundTaskIntervalSecs:default_perf_task_interval(),
			},
		}
	}
}
