//! # LibraryAir::Vine::Server::AirVinegRPCService::New::ImplAirService::Configuration::Restart: Handle a daemon restart request

impl ServerAirVinegRPCService {
	pub(in crate::Vine::Server::AirVinegRPCService::New::ImplAirService) async fn Restart(
		&self,

		request: Request<RestartRequest>,
	) -> std::result::Result<Response<RestartResponse>, Status> {
		let RequestData = request.into_inner();

		let request_id = RequestData.request_id.clone();

		if !RequestData.service.trim().is_empty() {
			let Canonical =
				match RequestData.service.trim().to_lowercase().as_str() {
					"authentication" | "auth" => "authentication",

					"updates" | "update" => "updates",

					"downloader" | "download" | "downloads" => "downloader",

					"indexing" | "index" | "indexer" => "indexing",

					_ => {
						let message = format!(
							"Unknown service '{}'; restartable services: \
						 authentication, updates, downloader, indexing",
							RequestData.service
						);

						dev_log!(
							"lifecycle",
							"[AirVinegRPCService] Restart refused: {}",
							message
						);

						return Ok(Response::new(RestartResponse {
							error: String::new(),
							message,
							request_id,
							success: false,
						}));
					},
				};

			let _ = self
				.AppState
				.UpdateServiceStatus(Canonical, ServiceStatus::Stopping)
				.await;

			let Outcome: Result<()> = match Canonical {
				"authentication" => {
					self.AuthService.StopBackgroundTasks().await;

					self.AuthService.StartBackgroundTasks().await.map(|_| ())
				},

				"updates" => {
					self.UpdateManager.StopBackgroundTasks().await;

					self.UpdateManager.StartBackgroundTasks().await
				},

				"downloader" => {
					self.DownloadManager.StopBackgroundTasks().await;

					self.DownloadManager
						.StartBackgroundTasks()
						.await
						.map(|_| ())
				},

				_ => self.FileIndexer.RecoverFromCorruption().await,
			};

			return match Outcome {
				Ok(()) => {
					let _ = self
						.AppState
						.UpdateServiceStatus(Canonical, ServiceStatus::Running)
						.await;

					Ok(Response::new(RestartResponse {
						error: String::new(),
						message: format!("Service '{}' restarted", Canonical),
						request_id,
						success: true,
					}))
				},

				Err(Why) => {
					let Message = Why.to_string();

					let _ = self
						.AppState
						.UpdateServiceStatus(
							Canonical,
							ServiceStatus::Error(Message.clone()),
						)
						.await;

					Ok(Response::new(RestartResponse {
						error: Message.clone(),
						message: format!(
							"Service '{}' restart failed: {}",
							Canonical, Message
						),
						request_id,
						success: false,
					}))
				},
			};
		}

		dev_log!(
			"lifecycle",
			"[AirVinegRPCService] Restart requested (force={})",
			RequestData.force
		);

		self.AppState.RequestRestart();

		Ok(Response::new(RestartResponse {
			error: String::new(),
			message: "Restart requested; the daemon is shutting down and \
			         will relaunch"
				.to_string(),
			request_id,
			success: true,
		}))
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
