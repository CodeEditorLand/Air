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
	/// Downloads a file with exponential backoff retry (2^retry seconds),
	/// calling `progress_callback` on success and on each retry attempt.
	///
	/// # Errors
	///
	/// Returns the last `AirError` after `MaxRetries` retries are exhausted.
	async fn DownloadFileWithRetry(
		&self,

		request_id:&str,

		url:String,

		DestinationPath:String,

		checksum:String,

		progress_callback:Option<Box<dyn Fn(f32) + Send>>,
	) -> Result<crate::Downloader::Type::DownloadResult::Struct> {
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

						let backoff_secs = 2u64.pow(retries as u32);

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
