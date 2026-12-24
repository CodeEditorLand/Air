impl Struct {
	/// Apply `Updates` to `Config` for `Section`; unknown keys and malformed
	/// values are refused with `AirError::Configuration`.
	pub fn ApplyConfigurationUpdates(
		Config:&mut AirConfig,

		Section:&str,

		Updates:&std::collections::HashMap<String, String>,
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
							let FileTypes:Vec<String> = Value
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

use std::{collections::HashMap, sync::Arc};
use bbtree::BBTreeMap;
use tokio::sync::{Mutex, Notify, RwLock};
use systemstat::{Platform, System};
use crate::AirError;
use crate::ApplicationState::ConnectionHealthReport::Struct as ConnectionHealthReport;
use crate::ApplicationState::ConnectionInfo::Struct as ConnectionInfo;
use crate::ApplicationState::ConnectionType::Enum as ConnectionType;
use crate::ApplicationState::PerformanceMetrics::Struct as PerformanceMetrics;
use crate::ApplicationState::RequestState::Enum as RequestState;
use crate::ApplicationState::RequestStatus::Struct as RequestStatus;
use crate::ApplicationState::ResourceUsage::Struct as ResourceUsage;
use crate::ApplicationState::ServiceStatus::Enum as ServiceStatus;
use crate::Configuration::AirConfiguration::Struct as AirConfig;
use crate::Configuration::ConfigurationManager;
use crate::Result;
use crate::Utility;
use crate::dev_log;
use crate::ApplicationState::ApplicationState::Struct;
