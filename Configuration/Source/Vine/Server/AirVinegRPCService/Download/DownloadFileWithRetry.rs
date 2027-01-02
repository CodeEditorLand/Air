//! # LibraryAir::Vine::Server::AirVinegRPCService::Download::DownloadFileWithRetry: downloads a file with exponential backoff retry (2^retry seconds), calling `progress_callback` on success and on each retry attempt

impl ServerAirVinegRPCService {
	/// Downloads a file with exponential backoff retry (2^retry seconds),
	/// calling `progress_callback` on success and on each retry attempt.
	///
	/// # Errors
	///
	/// Returns the last `AirError` after `MaxRetries` retries are exhausted.
	pub(in crate::Vine::Server::AirVinegRPCService) async fn DownloadFileWithRetry(
		&self,

		request_id: &str,

		url: String,

		DestinationPath: String,

		checksum: String,

		progress_callback: Option<Box<dyn Fn(f32) + Send>>,
	) -> Result<crate::Downloader::Type::DownloadResult::TypeDownloadResult>
	{
		let config = self.AppState.GetConfiguration().await.Downloader.clone();

		let mut retries = 0;

		loop {
			match self
				.DownloadManager
				.DownloadFile(
					url.clone(),
					DestinationPath.clone(),
					checksum.clone(),
				)
				.await
			{
				Ok(file_info) => {
					match progress_callback {
						Some(ref callback) => {
							callback(100.0);
						},

						None => {},
					}

					return Ok(file_info);
				},

				Err(e) => {
					if retries < config.MaxRetries as usize {
						retries += 1;

						// Shared bounded doubling: 2^retries seconds,
						// saturating instead of overflowing for a large
						// retry count.
						let backoff_secs = Hosted::Backoff::Millis::Fn(
							retries as u32,
							1_000,
							u64::MAX,
						) / 1_000;

						dev_log!(
							"grpc",
							"warn: [AirVinegRPCService] Download failed [ID: \
							 {}], retrying (attempt {}/{}): {} - Backing off \
							 {} seconds",
							request_id,
							retries,
							config.MaxRetries,
							e,
							backoff_secs
						);

						match progress_callback {
							Some(ref callback) => {
								// Notify retry attempts

								callback(
									(retries as f32 / config.MaxRetries as f32)
										* 10.0,
								);
							},

							None => {},
						}

						tokio::time::sleep(tokio::time::Duration::from_secs(
							backoff_secs,
						))
						.await;
					} else {
						dev_log!(
							"grpc",
							"error: [AirVinegRPCService] Download failed \
							 after {} retries [ID: {}]: {}",
							config.MaxRetries,
							request_id,
							e
						);

						return Err(e);
					}
				},
			}
		}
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
