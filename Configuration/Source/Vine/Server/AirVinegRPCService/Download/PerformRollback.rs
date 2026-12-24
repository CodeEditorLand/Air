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
	/// Checks that the rollback marker exists and is marked available, then
	/// removes it; no binaries or configuration are restored.
	///
	/// # Errors
	///
	/// Returns an error when the marker is missing, cannot be read, or does
	/// not contain `rollback_available=true`.
	async fn PerformRollback(&self, version:&str) -> Result<()> {
		let cache_dir = self.UpdateManager.GetLiveCacheDirectory().await?;

		let rollback_dir = cache_dir.join("rollback");

		let backup_file =
			rollback_dir.join(format!("backup-{}.marker", version));

		A!(Guard(
			backup_file.exists(),
			AirError::FileSystem(format!(
				"Rollback backup not found for version {}",
				version
			))
		));

		dev_log!(
			"grpc",
			"[AirVinegRPCService] Starting rollback for version {}",
			version
		);

		// Read backup marker
		let marker_content = A!(tokio::fs::read_to_string(&backup_file)
			.await
			|> Context("Failed to read backup marker"))?;

		// Parse marker content
		let mut timestamp = None;

		let mut rollback_available = false;

		for line in marker_content.lines() {
			match line.strip_prefix("timestamp=") {
				Some(value) => {
					timestamp = Some(value.to_string());
				},

				_ => {
					if line == "rollback_available=true" {
						rollback_available = true;
					}
				},
			}
		}

		A!(Guard(
			rollback_available,
			AirError::Validation(
				"Rollback not available for this version".to_string()
			)
		));

		// The marker records intent only; no binary or configuration restore is
		// performed here.

		dev_log!(
			"grpc",
			"[AirVinegRPCService] Rollback completed for version {} (backup \
			 timestamp: {:?})",
			version,
			timestamp
		);

		// Cleanup backup marker after successful rollback
		match tokio::fs::remove_file(&backup_file).await {
			Err(e) => {
				dev_log!(
					"grpc",
					"warn: [AirVinegRPCService] Failed to cleanup backup \
					 marker after rollback: {}",
					e
				);
			},

			Ok(_) => {},
		}

		Ok(())
	}
}
