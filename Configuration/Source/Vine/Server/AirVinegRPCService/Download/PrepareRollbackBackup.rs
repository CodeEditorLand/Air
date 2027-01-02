//! # LibraryAir::Vine::Server::AirVinegRPCService::Download::PrepareRollbackBackup: creates the `<cache>/rollback` directory and a `backup-<version>.marker` file recording the version, timestamp and `rollback_available=true`

impl ServerAirVinegRPCService {
	/// Creates the `<cache>/rollback` directory and a
	/// `backup-<version>.marker` file recording the version, timestamp and
	/// `rollback_available=true`.
	///
	/// # Errors
	///
	/// Returns `AirError::FileSystem` when the directory or marker cannot be
	/// created.
	pub(in crate::Vine::Server::AirVinegRPCService) async fn PrepareRollbackBackup(
		&self,

		version: &str,
	) -> Result<()> {
		let cache_dir = self.UpdateManager.GetLiveCacheDirectory().await?;

		let rollback_dir = cache_dir.join("rollback");

		// Create rollback directory if it doesn't exist
		match tokio::fs::create_dir_all(&rollback_dir).await {
			Err(e) => {
				return Err(AirError::FileSystem(format!(
					"Failed to create rollback directory: {}",
					e
				)));
			},

			Ok(_) => {},
		}

		// Create backup marker file with version
		let backup_file =
			rollback_dir.join(format!("backup-{}.marker", version));

		match tokio::fs::write(
			&backup_file,
			format!(
				"version={}\ntimestamp={}\nrollback_available=true",
				version,
				chrono::Utc::now().to_rfc3339()
			),
		)
		.await
		{
			Err(e) => {
				return Err(AirError::FileSystem(format!(
					"Failed to create backup marker: {}",
					e
				)));
			},

			Ok(_) => {},
		}

		dev_log!(
			"grpc",
			"[AirVinegRPCService] Rollback backup prepared for version {} at \
			 {:?}",
			version,
			backup_file
		);

		Ok(())
	}
}

use std::sync::Arc;

use tonic::{Request, Response, Status};
use tokio_stream::StreamExt as TokioStreamExt;
use async_trait::async_trait;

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
		Server::AirVinegRPCService::ServerAirVinegRPCService,
	},
	dev_log,
};
