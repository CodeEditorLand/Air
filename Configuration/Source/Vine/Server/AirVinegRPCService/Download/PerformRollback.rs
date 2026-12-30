impl Struct {

	/// Checks that the rollback marker exists and is marked available, then
	/// removes it; no binaries or configuration are restored.
	///
	/// # Errors
	///
	/// Returns an error when the marker is missing, cannot be read, or does
	/// not contain `rollback_available=true`.
	pub(in crate::Vine::Server::AirVinegRPCService) async fn PerformRollback(
		&self,

		version:&str,
	) -> Result<()> {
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

use std::{collections::HashMap, sync::Arc};

use bbtree::BBTreeMap;

use tonic::{Request, Response, Status};

use tokio_stream::StreamExt as TokioStreamExt;

use async_trait::async_trait;

use crate::{
	AirError,
	ApplicationState::{
		ConnectionType::Enum as ConnectionType,
		ServiceStatus::Enum as ServiceStatus,
	},
	Authentication::AuthenticationService::Struct as AuthenticationService,
	Downloader::DownloadManager::Struct as DownloadManager,
	Indexing::{
		FileIndexer::FileIndexer::Struct as FileIndexer,
		Store::QueryIndex::Max::{
			SearchMode::Enum as SearchMode,
			SearchQuery::Struct as SearchQuery,
		},
	},
	Result,
	Updates::Manager::UpdateManager::Struct as UpdateManager,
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
		Server::AirVinegRPCService::Struct,
	},
	dev_log,
};
