//! # LibraryAir::Vine::Server::AirVinegRPCService::New::ImplAirService::Updates::DownloadUpdate: Handle download update requests

impl ServerAirVinegRPCService {
	pub(in crate::Vine::Server::AirVinegRPCService::New::ImplAirService) async fn DownloadUpdate(
		&self,

		request: Request<DownloadRequest>,
	) -> std::result::Result<Response<DownloadResponse>, Status> {
		let RequestData = request.into_inner();

		let request_id = RequestData.request_id.clone();

		dev_log!(
			"grpc",
			"[AirVinegRPCService] Download update request received [ID: {}] - \
			 URL: {}, Destination: {}",
			request_id,
			RequestData.url,
			RequestData.destination_path
		);

		A!(self.AppState
			.RegisterRequest(request_id.clone(), "download_update".to_string())
			.await
			|> Internal_Status)?;

		// Validate URL is not empty
		if RequestData.url.is_empty() {
			let error_msg =
				crate::AirError::Validation("URL cannot be empty".to_string());

			self.AppState
				.UpdateRequestStatus(
					&request_id,

					crate::ApplicationState::RequestState::ApplicationStateRequestState::Failed(
						error_msg.to_string(),
					),

					None,
				)
				.await
				.ok();

			return Err(Status::invalid_argument(error_msg.to_string()));
		}

		// Validate URL format
		if !RequestData.url.starts_with("http://")
			&& !RequestData.url.starts_with("https://")
		{
			let error_msg = crate::AirError::Validation(
				"URL must start with http:// or https://".to_string(),
			);

			self.AppState
				.UpdateRequestStatus(
					&request_id,

					crate::ApplicationState::RequestState::ApplicationStateRequestState::Failed(
						error_msg.to_string(),
					),

					None,
				)
				.await
				.ok();

			return Err(Status::invalid_argument(error_msg.to_string()));
		}

		// Resolve the destination path (default to the cache directory)
		let destination = if RequestData.destination_path.is_empty() {
			// Default to the cache directory if not specified
			self.UpdateManager
				.GetLiveCacheDirectory()
				.await
				.map_err(|e| Status::internal(e.to_string()))?
				.join("update-latest.bin")
				.to_string_lossy()
				.to_string()
		} else {
			// Use provided destination
			let dest_path = std::path::Path::new(&RequestData.destination_path);

			match dest_path.parent() {
				Some(parent) => {
					if parent.as_os_str().is_empty() {
						// Bare filename: resolve under the cache directory
						self.UpdateManager
							.GetLiveCacheDirectory()
							.await
							.map_err(|e| Status::internal(e.to_string()))?
							.join(&RequestData.destination_path)
							.to_string_lossy()
							.to_string()
					} else {
						// Absolute or full path
						RequestData.destination_path.clone()
					}
				},

				None => RequestData.destination_path.clone(),
			}
		};

		// Check if destination directory exists and is writeable
		let dest_path = std::path::Path::new(&destination);

		match dest_path.parent() {
			Some(parent) => {
				A!(Guard(
					parent.exists(),
					Status::failed_precondition(format!(
						"Destination directory does not exist: {}",
						parent.display()
					))
				));

				// Test writeability
				match std::fs::write(parent.join(".write_test"), "") {
					Err(e) => {
						let error_msg = crate::AirError::FileSystem(format!(
							"Destination directory not writeable: {}",
							e
						));

						self.AppState
							.UpdateRequestStatus(
								&request_id,

								crate::ApplicationState::RequestState::ApplicationStateRequestState::Failed(error_msg.to_string()),

								None,
							)
							.await
							.ok();

						return Err(Status::permission_denied(
							error_msg.to_string(),
						));
					},

					Ok(_) => {},
				}

				// Cleanup test file
				let _ = std::fs::remove_file(parent.join(".write_test"));
			},

			None => {},
		}

		// Use download manager - includes SHA256 checksum verification,
		// progress tracking, and retry logic
		let download_result = self
			.DownloadManager
			.DownloadFile(
				RequestData.url,
				destination.clone(),
				RequestData.checksum,
			)
			.await;

		match download_result {
			Ok(result) => {
				self.AppState
					.UpdateRequestStatus(
						&request_id,

						crate::ApplicationState::RequestState::ApplicationStateRequestState::Completed,

						Some(100.0),
					)
					.await
					.ok();

				dev_log!(
					"grpc",
					"[AirVinegRPCService] Update downloaded successfully - \
					 Path: {}, Size: {}, Checksum: {}",
					result.path,
					result.size,
					result.checksum
				);

				Ok(Response::new(DownloadResponse {
					checksum: result.checksum,
					error: String::new(),
					file_path: result.path,
					file_size: result.size,
					request_id,
					success: true,
				}))
			},

			Err(crate::AirError::Network(e)) => {
				self.AppState
					.UpdateRequestStatus(
						&request_id,

						crate::ApplicationState::RequestState::ApplicationStateRequestState::Failed(
							e.clone(),
						),

						None,
					)
					.await
					.ok();

				dev_log!(
					"grpc",
					"error: [AirVinegRPCService] Download update network \
					 error: {}",
					e
				);

				Err(Status::unavailable(e))
			},

			Err(crate::AirError::FileSystem(e)) => {
				self.AppState
					.UpdateRequestStatus(
						&request_id,

						crate::ApplicationState::RequestState::ApplicationStateRequestState::Failed(
							e.clone(),
						),

						None,
					)
					.await
					.ok();

				dev_log!(
					"grpc",
					"error: [AirVinegRPCService] Download update filesystem \
					 error: {}",
					e
				);

				Err(Status::internal(e))
			},

			Err(e) => {
				self.AppState
					.UpdateRequestStatus(
						&request_id,

						crate::ApplicationState::RequestState::ApplicationStateRequestState::Failed(
							e.to_string(),
						),

						None,
					)
					.await
					.ok();

				dev_log!(
					"grpc",
					"error: [AirVinegRPCService] Download update failed: {}",
					e
				);

				Ok(Response::new(DownloadResponse {
					checksum: String::new(),
					error: e.to_string(),
					file_path: String::new(),
					file_size: 0,
					request_id,
					success: false,
				}))
			},
		}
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
