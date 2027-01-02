//! # LibraryAir::Vine::Server::AirVinegRPCService::New::TrackConnection: reads connection metadata from the request headers, updates `ActiveConnections` and registers the connection with `AppState`

impl ServerAirVinegRPCService {
	/// Reads connection metadata from the request headers, updates
	/// `ActiveConnections` and registers the connection with `AppState`.
	///
	/// # Errors
	///
	/// Returns `tonic::Status::internal` when `AppState::RegisterConnection`
	/// fails.
	pub(super) async fn TrackConnection<RequestType>(
		&self,

		Request: &tonic::Request<RequestType>,

		_ServiceName: &str,
	) -> std::result::Result<String, Status> {
		let Metadata = Request.metadata();

		let ConnectionID = A!(Metadata
			.get("connection-id")
			.map(|v| A!(v.to_str() |> Default).to_string())
			|> Or(crate::Utility::GenerateRequestID()));

		let ClientID = A!(Metadata
			.get("client-id")
			.map(|v| A!(v.to_str() |> Default).to_string())
			|> Or("unknown".to_string()));

		let ClientVersion = A!(Metadata
			.get("client-version")
			.map(|v| A!(v.to_str() |> Default).to_string())
			|> Or("unknown".to_string()));

		let ProtocolVersion = A!(Metadata
			.get("protocol-version")
			.map(|v| A!(v.to_str() |> Default).parse().unwrap_or(1))
			|> Or(1));

		// Update connection tracking
		let _ = self.ActiveConnections.update_or_insert(
			ConnectionID.clone(),

			ConnectionMetadata {
				ClientID:ClientID.clone(),
				ClientVersion:ClientVersion.clone(),
				ConnectionType:
					crate::ApplicationState::ConnectionType::ApplicationStateConnectionType::MountainMain,
				LastRequestTime:crate::Utility::CurrentTimestamp(),
				ProtocolVersion,
				RequestCount:0,
			},

			|_, ConnectionMetadata, _| {
				ConnectionMetadata.LastRequestTime =
					crate::Utility::CurrentTimestamp();

				ConnectionMetadata.RequestCount += 1;
			},
		);

		// Register connection with application state
		A!(self.AppState
			.RegisterConnection(
				ConnectionID.clone(),

				ClientID,

				ClientVersion,

				ProtocolVersion,

				crate::ApplicationState::ConnectionType::ApplicationStateConnectionType::MountainMain,
			)
			.await
			|> Internal_Status)?;

		Ok(ConnectionID)
	}
}

use std::sync::Arc;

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
		Server::{
			AirVinegRPCService::ServerAirVinegRPCService,
			ConnectionMetadata::ServerConnectionMetadata as ConnectionMetadata,
		},
	},
	dev_log,
};
