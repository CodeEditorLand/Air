//! # LibraryAir::Vine::Server::AirVinegRPCService::New::ImplAirService::Download::DownloadFile: Handle download requests from Mountain

impl ServerAirVinegRPCService {
	pub(in crate::Vine::Server::AirVinegRPCService::New::ImplAirService) async fn DownloadFile(
		&self,

		request: Request<DownloadRequest>,
	) -> std::result::Result<Response<DownloadResponse>, Status> {
		let RequestData = request.into_inner();

		let request_id = RequestData.request_id.clone();

		dev_log!(
			"grpc",
			"[AirVinegRPCService] Download request received [ID: {}] - URL: {}",
			request_id,
			RequestData.url
		);

		// Request ID for tracking (use provided or generate)
		let download_request_id = if request_id.is_empty() {
			crate::Utility::GenerateRequestID()
		} else {
			request_id.clone()
		};

		A!(self.AppState
			.RegisterRequest(
				download_request_id.clone(),

				"downloader".to_string(),
			)
			.await
			|> Internal_Status)?;

		// Validate URL
		if RequestData.url.is_empty() {
			let error_msg = "URL cannot be empty".to_string();

			self.AppState
				.UpdateRequestStatus(
					&download_request_id,

					crate::ApplicationState::RequestState::ApplicationStateRequestState::Failed(
						error_msg.clone(),
					),

					None,
				)
				.await
				.ok();

			return Ok(Response::new(DownloadResponse {
				checksum: String::new(),
				error: error_msg,
				file_path: String::new(),
				file_size: 0,
				request_id: download_request_id,
				success: false,
			}));
		}

		// Validate URL format
		if !MatchURLScheme(&RequestData.url) {
			let error_msg = format!("Invalid URL scheme: {}", RequestData.url);

			self.AppState
				.UpdateRequestStatus(
					&download_request_id,

					crate::ApplicationState::RequestState::ApplicationStateRequestState::Failed(
						error_msg.clone(),
					),

					None,
				)
				.await
				.ok();

			return Ok(Response::new(DownloadResponse {
				checksum: String::new(),
				error: error_msg,
				file_path: String::new(),
				file_size: 0,
				request_id: download_request_id,
				success: false,
			}));
		}

		// Resolve the destination path
		let DestinationPath = if RequestData.destination_path.is_empty() {
			// Use cache directory from configuration

			self.AppState
				.GetConfiguration()
				.await
				.Downloader
				.CacheDirectory
				.clone()
		} else {
			RequestData.destination_path.clone()
		};

		// Create the destination parent directory when missing
		let dest_path = std::path::Path::new(&DestinationPath);

		match dest_path.parent() {
			Some(parent) => {
				if !parent.exists() {
					match tokio::fs::create_dir_all(parent).await {
						Ok(_) => {
							dev_log!(
								"grpc",
								"[AirVinegRPCService] Created destination \
								 directory: {}",
								parent.display()
							);
						},

						Err(e) => {
							let error_msg = format!(
								"Failed to create destination directory: {}",
								e
							);

							self.AppState
								.UpdateRequestStatus(
									&download_request_id,

									crate::ApplicationState::RequestState::ApplicationStateRequestState::Failed(error_msg.clone()),

									None,
								)
								.await
								.ok();

							return Ok(Response::new(DownloadResponse {
								checksum: String::new(),
								error: error_msg,
								file_path: String::new(),
								file_size: 0,
								request_id: download_request_id,
								success: false,
							}));
						},
					}
				}
			},

			None => {},
		}

		// Set up granular progress callback mechanism
		let AppState = self.AppState.clone();

		let callback_request_id = download_request_id.clone();

		// Perform download with retry and progress tracking
		let result = self
			.DownloadFileWithRetry(
				&download_request_id,

				RequestData.url.clone(),

				DestinationPath,

				RequestData.checksum,

				Some(Box::new(move |progress:f32| {
					let state = AppState.clone();

					let id = callback_request_id.clone();

					Hosted::Execution::Spawn::Owned(Hosted::Execution::Lane::ExecutionLane::Background, async move {
						let _ = state
					.UpdateRequestStatus(
						&id,

						crate::ApplicationState::RequestState::ApplicationStateRequestState::InProgress,

						Some(progress),
					)
					.await;
					}).expect("Hosted::Execution spawn requires a Tokio runtime");
				})),
			)
			.await;

		match result {
			Ok(file_info) => {
				self.AppState
					.UpdateRequestStatus(
						&download_request_id,

						crate::ApplicationState::RequestState::ApplicationStateRequestState::Completed,

						Some(100.0),
					)
					.await
					.ok();

				dev_log!(
					"grpc",
					"[AirVinegRPCService] Download completed [ID: {}] - Size: \
					 {} bytes",
					download_request_id,
					file_info.size
				);

				Ok(Response::new(DownloadResponse {
					checksum: file_info.checksum,
					error: String::new(),
					file_path: file_info.path,
					file_size: file_info.size,
					request_id: download_request_id,
					success: true,
				}))
			},

			Err(e) => {
				self.AppState
					.UpdateRequestStatus(
						&download_request_id,

						crate::ApplicationState::RequestState::ApplicationStateRequestState::Failed(
							e.to_string(),
						),

						None,
					)
					.await
					.ok();

				dev_log!(
					"grpc",
					"error: [AirVinegRPCService] Download failed [ID: {}] - \
					 Error: {}",
					download_request_id,
					e
				);

				Ok(Response::new(DownloadResponse {
					checksum: String::new(),
					error: e.to_string(),
					file_path: String::new(),
					file_size: 0,
					request_id: download_request_id,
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
