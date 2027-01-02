//! # LibraryAir::Vine::Server::AirVinegRPCService::New::ImplAirService::Updates::ApplyUpdate: Handle apply update requests: verify the staged file, prepare a rollback marker and trigger graceful shutdown after returning the response

impl ServerAirVinegRPCService {
	pub(in crate::Vine::Server::AirVinegRPCService::New::ImplAirService) async fn ApplyUpdate(
		&self,

		request: Request<ApplyUpdateRequest>,
	) -> std::result::Result<Response<ApplyUpdateResponse>, Status> {
		let RequestData = request.into_inner();

		let request_id = RequestData.request_id.clone();

		dev_log!(
			"grpc",
			"[AirVinegRPCService] Apply update request received [ID: {}] - \
			 Version: {}, Path: {}",
			request_id,
			RequestData.version,
			RequestData.update_path
		);

		A!(self.AppState
			.RegisterRequest(request_id.clone(), "apply_update".to_string())
			.await
			|> Internal_Status)?;

		// Validate version
		if RequestData.version.is_empty() {
			let error_msg = crate::AirError::Validation(
				"version cannot be empty".to_string(),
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

		// Validate update path is not empty
		if RequestData.update_path.is_empty() {
			let error_msg = crate::AirError::Validation(
				"update_path cannot be empty".to_string(),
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

		let update_path = std::path::Path::new(&RequestData.update_path);

		// Validate update file exists
		if !update_path.exists() {
			let error_msg = crate::AirError::FileSystem(format!(
				"Update file not found: {}",
				RequestData.update_path
			));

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

			return Err(Status::not_found(error_msg.to_string()));
		}

		// Validate update file is readable and has content
		let metadata = A!(Take_Ok(std::fs::metadata(update_path), m, e, {
			let error_msg = crate::AirError::FileSystem(format!(
				"Failed to read update file metadata: {}",
				e
			));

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

			return Err(Status::internal(error_msg.to_string()));
		}));

		if metadata.len() == 0 {
			let error_msg =
				crate::AirError::Validation("Update file is empty".to_string());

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

			return Err(Status::failed_precondition(error_msg.to_string()));
		}

		// Prepare rollback capability before applying update
		let rollback_backup_path =
			self.PrepareRollbackBackup(&RequestData.version).await;

		match rollback_backup_path {
			Err(ref e) => {
				dev_log!(
					"grpc",
					"warn: [AirVinegRPCService] Failed to prepare rollback \
					 backup: {}. Proceeding without rollback capability.",
					e
				);
			},

			Ok(_) => {},
		}

		// Verify the update file exists and is non-empty (no checksum given)
		match self
			.UpdateManager
			.VerifyUpdate(&RequestData.update_path, None)
			.await
		{
			Ok(true) => {
				dev_log!(
					"grpc",
					"[AirVinegRPCService] Update verification successful, \
					 preparing for installation"
				);

				self.AppState
					.UpdateRequestStatus(
						&request_id,

						crate::ApplicationState::RequestState::ApplicationStateRequestState::Completed,

						Some(100.0),
					)
					.await
					.ok();

				// Trigger graceful shutdown after returning response
				let AppState = self.AppState.clone();

				let version = RequestData.version.clone();

				let self_clone = self.clone();

				Hosted::Execution::Spawn::Owned(
					Hosted::Execution::Lane::ExecutionLane::Background,
					async move {
						tokio::time::sleep(tokio::time::Duration::from_secs(2))
							.await;

						dev_log!(
							"grpc",
							"[AirVinegRPCService] Initiating graceful shutdown \
						 for update version {}",
							version
						);

						// Graceful shutdown implementation
						match AppState.StopAllBackgroundTasks().await {
							Err(e) => {
								dev_log!(
									"grpc",
									"error: [AirVinegRPCService] Failed to \
								 initiate graceful shutdown: {}",
									e
								);

								// Attempt rollback when graceful shutdown fails
								dev_log!(
									"grpc",
									"warn: [AirVinegRPCService] Rollback \
								 initiated due to graceful shutdown failure"
								);

								match self_clone.PerformRollback(&version).await
								{
									Err(rollback_error) => {
										dev_log!(
											"grpc",
											"error: [AirVinegRPCService] Rollback \
										 failed: {}",
											rollback_error
										);
									},

									Ok(_) => {
										dev_log!(
											"grpc",
											"[AirVinegRPCService] Rollback \
										 completed successfully"
										);
									},
								}
							},

							Ok(_) => {},
						}
					},
				)
				.expect("Hosted::Execution spawn requires a Tokio runtime");

				Ok(Response::new(ApplyUpdateResponse {
					error: String::new(),
					request_id,
					success: true,
				}))
			},

			Ok(false) => {
				let error_msg =
					"Update verification failed: checksum mismatch".to_string();

				self.AppState
					.UpdateRequestStatus(
						&request_id,

						crate::ApplicationState::RequestState::ApplicationStateRequestState::Failed(
							error_msg.clone(),
						),

						None,
					)
					.await
					.ok();

				dev_log!("grpc", "error: [AirVinegRPCService] {}", error_msg);

				// Clean up rollback backup if verification failed
				let _ = self.CleanupRollbackBackup(&RequestData.version).await;

				Err(Status::failed_precondition(error_msg))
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
					"error: [AirVinegRPCService] Update verification \
					 filesystem error: {}",
					e
				);

				// Clean up rollback backup if verification failed
				let _ = self.CleanupRollbackBackup(&RequestData.version).await;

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
					"error: [AirVinegRPCService] Update verification error: {}",
					e
				);

				// Clean up rollback backup if verification failed
				let _ = self.CleanupRollbackBackup(&RequestData.version).await;

				Ok(Response::new(ApplyUpdateResponse {
					error: e.to_string(),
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
