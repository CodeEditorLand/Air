use std::{collections::HashMap, sync::Arc};
use bbtree::BBTreeMap;
use tonic::{Request, Response, Status};
use tokio_stream::StreamExt as TokioStreamExt;
use async_trait::async_trait;
use crate::ApplicationState::ConnectionType::Enum as ConnectionType;
use crate::dev_log;
use crate::AirError;
use crate::ApplicationState::ApplicationState::Struct;
use crate::ApplicationState::ServiceStatus::Enum as ServiceStatus;
use crate::Authentication::AuthenticationService::Struct as AuthenticationService;
use crate::Downloader::DownloadManager::Struct as DownloadManager;
use crate::Indexing::FileIndexer::FileIndexer::Struct as FileIndexer;
use crate::Indexing::Store::QueryIndex::Max::SearchMode::Enum as SearchMode;
use crate::Indexing::Store::QueryIndex::Max::SearchQuery::Struct as SearchQuery;
use crate::Result;
use crate::Updates::Manager::UpdateManager::Struct as UpdateManager;
use crate::Utility::CurrentTimestamp;
use crate::Vine::Generated::air as air_generated;
use crate::Vine::Generated::air::ApplyUpdateRequest;
use crate::Vine::Generated::air::ApplyUpdateResponse;
use crate::Vine::Generated::air::AuthenticationRequest;
use crate::Vine::Generated::air::AuthenticationResponse;
use crate::Vine::Generated::air::ConfigurationRequest;
use crate::Vine::Generated::air::ConfigurationResponse;
use crate::Vine::Generated::air::DownloadRequest;
use crate::Vine::Generated::air::DownloadResponse;
use crate::Vine::Generated::air::DownloadStreamRequest;
use crate::Vine::Generated::air::DownloadStreamResponse;
use crate::Vine::Generated::air::FileInfoRequest;
use crate::Vine::Generated::air::FileInfoResponse;
use crate::Vine::Generated::air::FileResult;
use crate::Vine::Generated::air::HealthCheckRequest;
use crate::Vine::Generated::air::HealthCheckResponse;
use crate::Vine::Generated::air::IndexRequest;
use crate::Vine::Generated::air::IndexResponse;
use crate::Vine::Generated::air::MetricsRequest;
use crate::Vine::Generated::air::MetricsResponse;
use crate::Vine::Generated::air::ResourceLimitsRequest;
use crate::Vine::Generated::air::ResourceLimitsResponse;
use crate::Vine::Generated::air::ResourceUsageRequest;
use crate::Vine::Generated::air::ResourceUsageResponse;
use crate::Vine::Generated::air::RestartRequest;
use crate::Vine::Generated::air::RestartResponse;
use crate::Vine::Generated::air::SearchRequest;
use crate::Vine::Generated::air::SearchResponse;
use crate::Vine::Generated::air::StatusRequest;
use crate::Vine::Generated::air::StatusResponse;
use crate::Vine::Generated::air::UpdateCheckRequest;
use crate::Vine::Generated::air::UpdateCheckResponse;
use crate::Vine::Generated::air::UpdateConfigurationRequest;
use crate::Vine::Generated::air::UpdateConfigurationResponse;
use crate::Vine::Generated::air::air_service_server::AirService;
use crate::Vine::Server::AirVinegRPCService::Struct;

impl Struct {
	/// Creates the `<cache>/rollback` directory and a
	/// `backup-<version>.marker` file recording the version, timestamp and
	/// `rollback_available=true`.
	///
	/// # Errors
	///
	/// Returns `AirError::FileSystem` when the directory or marker cannot be
	/// created.
	async fn PrepareRollbackBackup(&self, version:&str) -> Result<()> {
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
