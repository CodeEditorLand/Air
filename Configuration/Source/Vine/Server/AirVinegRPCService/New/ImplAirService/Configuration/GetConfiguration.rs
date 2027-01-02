//! # LibraryAir::Vine::Server::AirVinegRPCService::New::ImplAirService::Configuration::GetConfiguration: Handle get configuration requests

impl ServerAirVinegRPCService {
	pub(in crate::Vine::Server::AirVinegRPCService::New::ImplAirService) async fn GetConfiguration(
		&self,

		request: Request<ConfigurationRequest>,
	) -> std::result::Result<Response<ConfigurationResponse>, Status> {
		let RequestData = request.into_inner();

		let request_id = RequestData.request_id.clone();

		dev_log!(
			"grpc",
			"[AirVinegRPCService] Get configuration request: section='{}'",
			RequestData.section
		);

		// Get configuration from ApplicationState
		let config = self.AppState.GetConfiguration().await;

		let mut config_map = BBTreeMap::new();

		// Serialize config to map, filter by section if specified
		match RequestData.section.as_str() {
			"grpc" => {
				config_map.insert(
					"bind_address".to_string(),
					config.gRPC.BindAddress.clone(),
				);

				config_map.insert(
					"max_connections".to_string(),
					config.gRPC.MaxConnections.to_string(),
				);

				config_map.insert(
					"request_timeout_secs".to_string(),
					config.gRPC.RequestTimeoutSecs.to_string(),
				);
			},

			"authentication" => {
				config_map.insert(
					"enabled".to_string(),
					config.Authentication.Enabled.to_string(),
				);

				config_map.insert(
					"credentials_path".to_string(),
					"***REDACTED***".to_string(),
				);

				config_map.insert(
					"token_expiration_hours".to_string(),
					config.Authentication.TokenExpirationHours.to_string(),
				);

				config_map.insert(
					"max_sessions".to_string(),
					config.Authentication.MaxSessions.to_string(),
				);
			},

			"updates" => {
				config_map.insert(
					"enabled".to_string(),
					config.Updates.Enabled.to_string(),
				);

				config_map.insert(
					"check_interval_hours".to_string(),
					config.Updates.CheckIntervalHours.to_string(),
				);

				config_map.insert(
					"update_server_url".to_string(),
					config.Updates.UpdateServerURL.clone(),
				);

				config_map.insert(
					"auto_download".to_string(),
					config.Updates.AutoDownload.to_string(),
				);

				config_map.insert(
					"auto_install".to_string(),
					config.Updates.AutoInstall.to_string(),
				);

				config_map.insert(
					"channel".to_string(),
					config.Updates.Channel.clone(),
				);
			},

			"downloader" => {
				config_map.insert(
					"enabled".to_string(),
					config.Downloader.Enabled.to_string(),
				);

				config_map.insert(
					"max_concurrent_downloads".to_string(),
					config.Downloader.MaxConcurrentDownloads.to_string(),
				);

				config_map.insert(
					"download_timeout_secs".to_string(),
					config.Downloader.DownloadTimeoutSecs.to_string(),
				);

				config_map.insert(
					"max_retries".to_string(),
					config.Downloader.MaxRetries.to_string(),
				);

				config_map.insert(
					"cache_directory".to_string(),
					config.Downloader.CacheDirectory.clone(),
				);
			},

			"indexing" => {
				config_map.insert(
					"enabled".to_string(),
					config.Indexing.Enabled.to_string(),
				);

				config_map.insert(
					"max_file_size_mb".to_string(),
					config.Indexing.MaxFileSizeMb.to_string(),
				);

				config_map.insert(
					"file_types".to_string(),
					config.Indexing.FileTypes.join(","),
				);

				config_map.insert(
					"update_interval_minutes".to_string(),
					config.Indexing.UpdateIntervalMinutes.to_string(),
				);

				config_map.insert(
					"index_directory".to_string(),
					config.Indexing.IndexDirectory.clone(),
				);

				config_map.insert(
					"max_parallel_indexing".to_string(),
					config.Indexing.MaxParallelIndexing.to_string(),
				);
			},

			"logging" => {
				config_map
					.insert("level".to_string(), config.Logging.Level.clone());

				config_map.insert(
					"file_path".to_string(),
					config.Logging.FilePath.clone().unwrap_or_default(),
				);

				config_map.insert(
					"console_enabled".to_string(),
					config.Logging.ConsoleEnabled.to_string(),
				);

				config_map.insert(
					"max_file_size_mb".to_string(),
					config.Logging.MaxFileSizeMb.to_string(),
				);

				config_map.insert(
					"max_files".to_string(),
					config.Logging.MaxFiles.to_string(),
				);
			},

			"performance" => {
				config_map.insert(
					"memory_limit_mb".to_string(),
					config.Performance.MemoryLimitMb.to_string(),
				);

				config_map.insert(
					"cpu_limit_percent".to_string(),
					config.Performance.CPULimitPercent.to_string(),
				);

				config_map.insert(
					"disk_limit_mb".to_string(),
					config.Performance.DiskLimitMb.to_string(),
				);

				config_map.insert(
					"background_task_interval_secs".to_string(),
					config.Performance.BackgroundTaskIntervalSecs.to_string(),
				);
			},

			_ => {
				// Unknown or empty section: return the `_grpc_enabled` marker
				config_map
					.insert("_grpc_enabled".to_string(), "true".to_string());
			},
		}

		Ok(Response::new(ConfigurationResponse {
			configuration: config_map.into_iter().collect(),
			error: String::new(),
			request_id,
		}))
	}
}

use std::sync::Arc;

use tonic::{Request, Response, Status};
use tokio_stream::StreamExt as TokioStreamExt;
use async_trait::async_trait;
use bbtree::unsync::BBTreeMap;

use crate::{
	AirError,
	ApplicationState::{
		ConnectionType::ApplicationStateConnectionType as ConnectionType,
		ServiceStatus::ApplicationStateServiceStatus as ServiceStatus,
	},
	Authentication::AuthenticationService::AuthenticationAuthenticationService as AuthenticationService,
	Downloader::DownloadManager::DownloaderDownloadManager as DownloadManager,
	Indexing::{
		FileIndexer::FileIndexer::FileIndexerFileIndexer as FileIndexer,
		Store::QueryIndex::Max::{
			SearchMode::MaxSearchMode as SearchMode,
			SearchQuery::{
				MaxSearchQuery as SearchQueryBody,
				SearchQueryRow as SearchQuery,
			},
		},
	},
	Result,
	Updates::Manager::UpdateManager::ManagerUpdateManager as UpdateManager,
	Utility::CurrentTimestamp,
	Vine::{
		Generated::{
			air as air_generated,
			air::{
				ApplyUpdateRequest,
				ApplyUpdateResponse,
				AuthenticationRequest,
				AuthenticationResponse,
				ConfigurationRequest,
				ConfigurationResponse,
				DownloadRequest,
				DownloadResponse,
				DownloadStreamRequest,
				DownloadStreamResponse,
				FileInfoRequest,
				FileInfoResponse,
				FileResult,
				HealthCheckRequest,
				HealthCheckResponse,
				IndexRequest,
				IndexResponse,
				MetricsRequest,
				MetricsResponse,
				ResourceLimitsRequest,
				ResourceLimitsResponse,
				ResourceUsageRequest,
				ResourceUsageResponse,
				RestartRequest,
				RestartResponse,
				SearchRequest,
				SearchResponse,
				StatusRequest,
				StatusResponse,
				UpdateCheckRequest,
				UpdateCheckResponse,
				UpdateConfigurationRequest,
				UpdateConfigurationResponse,
				air_service_server::AirService,
			},
		},
		Server::{
			AirVinegRPCService::ServerAirVinegRPCService,
			CalculateChunkChecksum::Fn as CalculateChunkChecksum,
			CalculateFileChecksum::Fn as CalculateFileChecksum,
			MatchURLScheme::Fn as MatchURLScheme,
		},
	},
	dev_log,
};
