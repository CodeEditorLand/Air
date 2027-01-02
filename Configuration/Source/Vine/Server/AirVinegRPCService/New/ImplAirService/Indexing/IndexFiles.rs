//! # LibraryAir::Vine::Server::AirVinegRPCService::New::ImplAirService::Indexing::IndexFiles: Handle file indexing requests from Mountain

impl ServerAirVinegRPCService {
	pub(in crate::Vine::Server::AirVinegRPCService::New::ImplAirService) async fn IndexFiles(
		&self,

		request: Request<IndexRequest>,
	) -> std::result::Result<Response<IndexResponse>, Status> {
		let RequestData = request.into_inner();

		let request_id = RequestData.request_id;

		dev_log!(
			"grpc",
			"[AirVinegRPCService] Index request received [ID: {}] - Path: {}",
			request_id,
			RequestData.path
		);

		A!(self.AppState
			.RegisterRequest(request_id.clone(), "indexing".to_string())
			.await
			|> Internal_Status)?;

		let result = self
			.FileIndexer
			.IndexDirectory(
				RequestData.path,
				RequestData.patterns,
				RequestData.exclude_patterns,
				RequestData.max_depth,
			)
			.await;

		match result {
			Ok(index_info) => {
				self.AppState
					.UpdateRequestStatus(
						&request_id,

						crate::ApplicationState::RequestState::ApplicationStateRequestState::Completed,

						Some(100.0),
					)
					.await
					.ok();

				Ok(Response::new(air_generated::IndexResponse {
					error: String::new(),
					files_indexed: index_info.Body.files_indexed,
					request_id,
					success: true,
					total_size: index_info.Body.total_size,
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

				Ok(Response::new(air_generated::IndexResponse {
					error: e.to_string(),
					files_indexed: 0,
					request_id,
					success: false,
					total_size: 0,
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
