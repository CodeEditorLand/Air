//! # LibraryAir::Vine::Server::AirVinegRPCService: the concrete `AirService` implementation holding shared service handles and active connection metadata

pub mod New;

pub mod Download;

/// The concrete `AirService` implementation holding shared service handles and
/// active connection metadata.
#[derive(Clone)]
pub struct ServerAirVinegRPCService {

	/// Shared application state.
	AppState:Arc<crate::ApplicationState::ApplicationState::ApplicationStateApplicationState>,

	/// Authentication service used by `authenticate`.
	AuthService:Arc<AuthenticationService>,

	/// Update manager used by the update RPCs.
	UpdateManager:Arc<UpdateManager>,

	/// Download manager used by `download_update`.
	DownloadManager:Arc<DownloadManager>,

	/// File indexer used by `index_files`, `search_files` and `get_file_info`.
	FileIndexer:Arc<FileIndexer>,

	/// Active connections keyed by connection id.
	ActiveConnections:Arc<BBTreeMap<String, ConnectionMetadata>>,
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
		Server::ConnectionMetadata::ServerConnectionMetadata as ConnectionMetadata,
	},
	dev_log,
};
