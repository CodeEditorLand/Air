//! # LibraryAir::Vine::Server::AirVinegRPCService::New::New: creates a new instance of the Air gRPC service with an empty connection map

impl ServerAirVinegRPCService {
	/// Creates a new instance of the Air gRPC service with an empty connection
	/// map.
	pub fn new(
		AppState:Arc<crate::ApplicationState::ApplicationState::ApplicationStateApplicationState>,

		AuthService: Arc<AuthenticationService>,

		UpdateManager: Arc<UpdateManager>,

		DownloadManager: Arc<DownloadManager>,

		FileIndexer: Arc<FileIndexer>,
	) -> Self {
		dev_log!("grpc", "[AirVinegRPCService] New instance created");

		Self {
			ActiveConnections: Arc::new(BBTreeMap::new()),

			AppState,

			AuthService,

			DownloadManager,

			FileIndexer,

			UpdateManager,
		}
	}
}

use std::sync::Arc;

use bbtree::BBTreeMap;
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
