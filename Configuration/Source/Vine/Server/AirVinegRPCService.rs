pub mod New;

pub mod Download;

/// The concrete `AirService` implementation holding shared service handles and
/// active connection metadata.
#[derive(Clone)]
pub struct Struct {

	/// Shared application state.
	AppState:Arc<crate::ApplicationState::ApplicationState::Struct>,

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

use std::{collections::HashMap, sync::Arc};

use bbtree::BBTreeMap;

use tonic::{Request, Response, Status};

use tokio_stream::StreamExt as TokioStreamExt;

use async_trait::async_trait;

use crate::{
	AirError,
	ApplicationState::{
		ConnectionType::Enum as ConnectionType,
		ServiceStatus::Enum as ServiceStatus,
	},
	Authentication::AuthenticationService::Struct as AuthenticationService,
	Downloader::DownloadManager::Struct as DownloadManager,
	Indexing::{
		FileIndexer::FileIndexer::Struct as FileIndexer,
		Store::QueryIndex::Max::{
			SearchMode::Enum as SearchMode,
			SearchQuery::Struct as SearchQuery,
		},
	},
	Result,
	Updates::Manager::UpdateManager::Struct as UpdateManager,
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
		Server::ConnectionMetadata::Struct as ConnectionMetadata,
	},
	dev_log,
};
