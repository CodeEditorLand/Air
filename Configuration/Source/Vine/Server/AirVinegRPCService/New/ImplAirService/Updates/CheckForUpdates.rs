//! # LibraryAir::Vine::Server::AirVinegRPCService::New::ImplAirService::Updates::CheckForUpdates: Handle update check requests from Mountain

impl ServerAirVinegRPCService {
	pub(in crate::Vine::Server::AirVinegRPCService::New::ImplAirService) async fn CheckForUpdates(
		&self,

		request: Request<UpdateCheckRequest>,
	) -> std::result::Result<Response<UpdateCheckResponse>, Status> {
		let RequestData = request.into_inner();

		let request_id = RequestData.request_id.clone();

		dev_log!(
			"grpc",
			"[AirVinegRPCService] Update check request received [ID: {}] - \
			 Version: {}, Channel: {}",
			request_id,
			RequestData.current_version,
			RequestData.channel
		);

		A!(self.AppState
			.RegisterRequest(request_id.clone(), "updates".to_string())
			.await
			|> Internal_Status)?;

		// Validate CurrentVersion
		if RequestData.current_version.is_empty() {
			let ErrorMessage = crate::AirError::Validation(
				"CurrentVersion cannot be empty".to_string(),
			);

			self.AppState
				.UpdateRequestStatus(
					&request_id,

					crate::ApplicationState::RequestState::ApplicationStateRequestState::Failed(
						ErrorMessage.to_string(),
					),

					None,
				)
				.await
				.ok();

			return Err(Status::invalid_argument(ErrorMessage.to_string()));
		}

		// Validate channel
		let ValidChannels = ["stable", "beta", "nightly"];

		let Channel = if RequestData.channel.is_empty() {
			"stable".to_string()
		} else {
			RequestData.channel.clone()
		};

		if !ValidChannels.contains(&Channel.as_str()) {
			let ErrorMessage = format!(
				"Invalid channel: {}. Valid values are: {}",
				Channel,
				ValidChannels.join(", ")
			);

			self.AppState
				.UpdateRequestStatus(
					&request_id,

					crate::ApplicationState::RequestState::ApplicationStateRequestState::Failed(
						ErrorMessage.clone(),
					),

					None,
				)
				.await
				.ok();

			return Err(Status::invalid_argument(ErrorMessage));
		}

		// Check for updates using UpdateManager
		let result = self.UpdateManager.CheckForUpdates().await;

		match result {
			Ok(UpdateInfo) => {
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
					"[AirVinegRPCService] Update check successful - \
					 Available: {}",
					UpdateInfo.is_some()
				);

				Ok(Response::new(air_generated::UpdateCheckResponse {
					checksum: A!(UpdateInfo
						.as_ref()
						.map(|info| info.checksum.clone())
						|> Default),
					download_url: A!(UpdateInfo
						.as_ref()
						.map(|info| info.download_url.clone())
						|> Default),
					error: String::new(),
					release_notes: A!(UpdateInfo
						.as_ref()
						.map(|info| info.release_notes.clone())
						|> Default),
					request_id,
					signature: A!(UpdateInfo
						.as_ref()
						.and_then(|info| info.signature.clone())
						|> Default),
					update_available: UpdateInfo.is_some(),
					version: A!(UpdateInfo
						.as_ref()
						.map(|info| info.version.clone())
						|> Default),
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
					"error: [AirVinegRPCService] Network error during update \
					 check: {}",
					e
				);

				Err(Status::unavailable(e))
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
					"error: [AirVinegRPCService] Update check failed: {}",
					e
				);

				Ok(Response::new(air_generated::UpdateCheckResponse {
					checksum: String::new(),
					download_url: String::new(),
					error: e.to_string(),
					release_notes: String::new(),
					request_id,
					signature: String::new(),
					update_available: false,
					version: String::new(),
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
