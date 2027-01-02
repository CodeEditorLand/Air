//! # LibraryAir::Vine::Server::AirVinegRPCService::Download::CleanupRollbackBackup: removes the `backup-<version>.marker` file when it exists

impl ServerAirVinegRPCService {
	/// Removes the `backup-<version>.marker` file when it exists.
	///
	/// # Errors
	///
	/// Returns `AirError::FileSystem` when the marker exists but cannot be
	/// removed.
	pub(in crate::Vine::Server::AirVinegRPCService) async fn CleanupRollbackBackup(
		&self,

		version: &str,
	) -> Result<()> {
		let cache_dir = self.UpdateManager.GetLiveCacheDirectory().await?;

		let rollback_dir = cache_dir.join("rollback");

		let backup_file =
			rollback_dir.join(format!("backup-{}.marker", version));

		if backup_file.exists() {
			match tokio::fs::remove_file(&backup_file).await {
				Err(e) => {
					return Err(AirError::FileSystem(format!(
						"Failed to cleanup rollback backup: {}",
						e
					)));
				},

				Ok(_) => {},
			}

			dev_log!(
				"grpc",
				"[AirVinegRPCService] Rollback backup cleaned up for version \
				 {}",
				version
			);
		}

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
