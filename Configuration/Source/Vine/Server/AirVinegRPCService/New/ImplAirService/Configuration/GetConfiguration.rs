//! # LibraryAir::Vine::Server::AirVinegRPCService::New::ImplAirService::Configuration::GetConfiguration: Handle get configuration requests

impl ServerAirVinegRPCService {
	pub(in crate::Vine::Server::AirVinegRPCService::New::ImplAirService) async fn GetConfiguration(
		&self,

		request: Request<ConfigurationRequest>,
	) -> std::result::Result<Response<ConfigurationResponse>, Status> {
		let RequestData = request.into_inner();

		let request_id = RequestData.request_id.clone();

		dev_log!(
			"grpc",
			"[AirVinegRPCService] Get configuration request: section='{}'",
			RequestData.section
		);

		// Get configuration from ApplicationState
		let config = self.AppState.GetConfiguration().await;

		// Serialize config to map, filter by section if specified; the section
		// table owns the keys, the values and the credentials redaction.
		let config_map = match crate::Configuration::Section::Get_Section(
			&*config,
			&RequestData.section,
			true,
		) {
			Some(Map) => Map,

			None => {
				// Unknown or empty section: return the `_grpc_enabled` marker
				let mut Map = BBTreeMap::new();

				Map.insert("_grpc_enabled".to_string(), "true".to_string());

				Map
			},
		};

		Ok(Response::new(ConfigurationResponse {
			configuration: config_map.into_iter().collect(),
			error: String::new(),
			request_id,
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
