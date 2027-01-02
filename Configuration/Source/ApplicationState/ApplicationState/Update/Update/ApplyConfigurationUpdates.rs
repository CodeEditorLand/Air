//! # ApplicationState::ApplicationState::Update::Update::ApplyConfigurationUpdates: apply `Updates` to `Config` for `Section`; unknown keys and malformed values are refused with `AirError::Configuration`

impl ApplicationStateApplicationState {
	/// Apply `Updates` to `Config` for `Section`; unknown keys and malformed
	/// values are refused with `AirError::Configuration`.
	pub fn ApplyConfigurationUpdates(
		Config: &mut AirConfig,

		Section: &str,

		Updates: &BBTreeMap<String, String>,
	) -> Result<()> {
		for (Key, Value) in Updates {
			match Section {
				"grpc" => {
					match Key.as_str() {
						"bind_address" => {
							Config.gRPC.BindAddress = Value.clone();
						},

						"max_connections" => {
							Config.gRPC.MaxConnections =
								Self::ParseU32(Key, Value)?;
						},

						"request_timeout_secs" => {
							Config.gRPC.RequestTimeoutSecs =
								Self::ParseU64(Key, Value)?;
						},

						_ => return Err(Self::UnknownKey(Section, Key)),
					}
				},

				"authentication" => {
					match Key.as_str() {
						"enabled" => {
							Config.Authentication.Enabled =
								Self::ParseBool(Key, Value)?;
						},

						"credentials_path" => {
							Config.Authentication.CredentialsPath =
								Value.clone();
						},

						"token_expiration_hours" => {
							Config.Authentication.TokenExpirationHours =
								Self::ParseU32(Key, Value)?;
						},

						"max_sessions" => {
							Config.Authentication.MaxSessions =
								Self::ParseU32(Key, Value)?;
						},

						_ => return Err(Self::UnknownKey(Section, Key)),
					}
				},

				"updates" => {
					match Key.as_str() {
						"enabled" => {
							Config.Updates.Enabled =
								Self::ParseBool(Key, Value)?;
						},

						"check_interval_hours" => {
							Config.Updates.CheckIntervalHours =
								Self::ParseU32(Key, Value)?;
						},

						"update_server_url" => {
							Config.Updates.UpdateServerURL = Value.clone();
						},

						"auto_download" => {
							Config.Updates.AutoDownload =
								Self::ParseBool(Key, Value)?;
						},

						"auto_install" => {
							Config.Updates.AutoInstall =
								Self::ParseBool(Key, Value)?;
						},

						"channel" => {
							Config.Updates.Channel = Value.clone();
						},

						_ => return Err(Self::UnknownKey(Section, Key)),
					}
				},

				"downloader" => {
					match Key.as_str() {
						"enabled" => {
							Config.Downloader.Enabled =
								Self::ParseBool(Key, Value)?;
						},

						"max_concurrent_downloads" => {
							Config.Downloader.MaxConcurrentDownloads =
								Self::ParseU32(Key, Value)?;
						},

						"download_timeout_secs" => {
							Config.Downloader.DownloadTimeoutSecs =
								Self::ParseU64(Key, Value)?;
						},

						"max_retries" => {
							Config.Downloader.MaxRetries =
								Self::ParseU32(Key, Value)?;
						},

						"cache_directory" => {
							Config.Downloader.CacheDirectory = Value.clone();
						},

						_ => return Err(Self::UnknownKey(Section, Key)),
					}
				},

				"indexing" => {
					match Key.as_str() {
						"enabled" => {
							Config.Indexing.Enabled =
								Self::ParseBool(Key, Value)?;
						},

						"max_file_size_mb" => {
							Config.Indexing.MaxFileSizeMb =
								Self::ParseU32(Key, Value)?;
						},

						"file_types" => {
							let FileTypes: Vec<String> = Value
								.split(',')
								.map(|Each| Each.trim().to_string())
								.filter(|Each| !Each.is_empty())
								.collect();

							if FileTypes.is_empty() {
								return Err(AirError::Configuration(format!(
									"Invalid value for '{}': at least one file \
								 type is required",
									Key
								)));
							}

							Config.Indexing.FileTypes = FileTypes;
						},

						"update_interval_minutes" => {
							Config.Indexing.UpdateIntervalMinutes =
								Self::ParseU32(Key, Value)?;
						},

						"index_directory" => {
							Config.Indexing.IndexDirectory = Value.clone();
						},

						"max_parallel_indexing" => {
							Config.Indexing.MaxParallelIndexing =
								Self::ParseU32(Key, Value)?;
						},

						_ => return Err(Self::UnknownKey(Section, Key)),
					}
				},

				"logging" => {
					match Key.as_str() {
						"level" => {
							Config.Logging.Level = Value.clone();
						},

						"file_path" => {
							Config.Logging.FilePath = if Value.is_empty() {
								None
							} else {
								Some(Value.clone())
							};
						},

						"console_enabled" => {
							Config.Logging.ConsoleEnabled =
								Self::ParseBool(Key, Value)?;
						},

						"max_file_size_mb" => {
							Config.Logging.MaxFileSizeMb =
								Self::ParseU32(Key, Value)?;
						},

						"max_files" => {
							Config.Logging.MaxFiles =
								Self::ParseU32(Key, Value)?;
						},

						_ => return Err(Self::UnknownKey(Section, Key)),
					}
				},

				"performance" => {
					match Key.as_str() {
						"memory_limit_mb" => {
							Config.Performance.MemoryLimitMb =
								Self::ParseU32(Key, Value)?;
						},

						"cpu_limit_percent" => {
							Config.Performance.CPULimitPercent =
								Self::ParseU32(Key, Value)?;
						},

						"disk_limit_mb" => {
							Config.Performance.DiskLimitMb =
								Self::ParseU32(Key, Value)?;
						},

						"background_task_interval_secs" => {
							Config.Performance.BackgroundTaskIntervalSecs =
								Self::ParseU64(Key, Value)?;
						},

						_ => return Err(Self::UnknownKey(Section, Key)),
					}
				},

				_ => {
					return Err(AirError::Configuration(format!(
						"Unknown configuration section: {}",
						Section
					)));
				},
			}
		}

		Ok(())
	}
}

use std::sync::Arc;

use bbtree::unsync::BBTreeMap;
use tokio::sync::{Mutex, Notify, RwLock};
use systemstat::{Platform, System};

use crate::{
	AirError,
	ApplicationState::{
		ApplicationState::ApplicationStateApplicationState,
		ConnectionHealthReport::ApplicationStateConnectionHealthReport as ConnectionHealthReport,
		ConnectionInfo::ApplicationStateConnectionInfo as ConnectionInfo,
		ConnectionType::ApplicationStateConnectionType as ConnectionType,
		PerformanceMetrics::ApplicationStatePerformanceMetrics as PerformanceMetrics,
		RequestState::ApplicationStateRequestState as RequestState,
		RequestStatus::ApplicationStateRequestStatus as RequestStatus,
		ResourceUsage::ApplicationStateResourceUsage as ResourceUsage,
		ServiceStatus::ApplicationStateServiceStatus as ServiceStatus,
	},
	Configuration::{
		AirConfiguration::ConfigurationAirConfiguration as AirConfig,
		ConfigurationManager,
	},
	Result,
	Utility,
	dev_log,
};
