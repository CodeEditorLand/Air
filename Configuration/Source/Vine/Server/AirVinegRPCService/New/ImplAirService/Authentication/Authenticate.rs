//! # LibraryAir::Vine::Server::AirVinegRPCService::New::ImplAirService::Authentication::Authenticate: Handle authentication requests from Mountain

impl ServerAirVinegRPCService {
	pub(in crate::Vine::Server::AirVinegRPCService::New::ImplAirService) async fn Authenticate(
		&self,

		Request: Request<AuthenticationRequest>,
	) -> std::result::Result<Response<AuthenticationResponse>, Status> {
		// Track connection before consuming Request
		let ConnectionID =
			self.TrackConnection(&Request, "authentication").await?;

		let RequestData = Request.into_inner();

		let request_id = RequestData.request_id.clone();

		dev_log!(
			"grpc",
			"[AirVinegRPCService] Authentication request received [ID: {}] \
			 [Connection: {}]",
			request_id,
			ConnectionID
		);

		A!(self.AppState
			.RegisterRequest(request_id.clone(), "authentication".to_string())
			.await
			|> Internal_Status)?;

		// Additional security validation
		if RequestData.username.is_empty()
			|| RequestData.password.is_empty()
			|| RequestData.provider.is_empty()
		{
			let ErrorMessage = "Invalid authentication parameters".to_string();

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

			return Ok(Response::new(air_generated::AuthenticationResponse {
				error: ErrorMessage,
				request_id,
				success: false,
				token: String::new(),
			}));
		}

		// Clone needed data before moving RequestData
		let username_for_log = RequestData.username.clone();

		let password = RequestData.password;

		let provider = RequestData.provider;

		let result = self
			.AuthService
			.AuthenticateUser(RequestData.username, password, provider)
			.await;

		match result {
			Ok(token) => {
				self.AppState
					.UpdateRequestStatus(
						&request_id,

						crate::ApplicationState::RequestState::ApplicationStateRequestState::Completed,

						Some(100.0),
					)
					.await
					.ok();

				// Log successful authentication
				dev_log!(
					"grpc",
					"[AirVinegRPCService] Authentication successful for user: \
					 {} [Connection: {}]",
					username_for_log,
					ConnectionID
				);

				Ok(Response::new(air_generated::AuthenticationResponse {
					error: String::new(),
					request_id,
					success: true,
					token,
				}))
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

				// Log failed authentication attempt
				dev_log!(
					"grpc",
					"warn: [AirVinegRPCService] Authentication failed for \
					 user: {} [Connection: {}] - {}",
					username_for_log,
					ConnectionID,
					e
				);

				Ok(Response::new(air_generated::AuthenticationResponse {
					error: e.to_string(),
					request_id,
					success: false,
					token: String::new(),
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
