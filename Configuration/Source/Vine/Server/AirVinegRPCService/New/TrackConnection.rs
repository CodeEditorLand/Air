use std::{collections::HashMap, sync::Arc};
use bbtree::BBTreeMap;
use tonic::{Request, Response, Status};
use tokio_stream::StreamExt as TokioStreamExt;
use async_trait::async_trait;
use crate::ApplicationState::ConnectionType::Enum as ConnectionType;
use crate::dev_log;
use crate::AirError;
use crate::ApplicationState::ApplicationState::Struct;
use crate::ApplicationState::ServiceStatus::Enum as ServiceStatus;
use crate::Authentication::AuthenticationService::Struct as AuthenticationService;
use crate::Downloader::DownloadManager::Struct as DownloadManager;
use crate::Indexing::FileIndexer::FileIndexer::Struct as FileIndexer;
use crate::Indexing::Store::QueryIndex::Max::SearchMode::Enum as SearchMode;
use crate::Indexing::Store::QueryIndex::Max::SearchQuery::Struct as SearchQuery;
use crate::Result;
use crate::Updates::Manager::UpdateManager::Struct as UpdateManager;
use crate::Utility::CurrentTimestamp;
use crate::Vine::Generated::air as air_generated;
use crate::Vine::Generated::air::ApplyUpdateRequest;
use crate::Vine::Generated::air::ApplyUpdateResponse;
use crate::Vine::Generated::air::AuthenticationRequest;
use crate::Vine::Generated::air::AuthenticationResponse;
use crate::Vine::Generated::air::ConfigurationRequest;
use crate::Vine::Generated::air::ConfigurationResponse;
use crate::Vine::Generated::air::DownloadRequest;
use crate::Vine::Generated::air::DownloadResponse;
use crate::Vine::Generated::air::DownloadStreamRequest;
use crate::Vine::Generated::air::DownloadStreamResponse;
use crate::Vine::Generated::air::FileInfoRequest;
use crate::Vine::Generated::air::FileInfoResponse;
use crate::Vine::Generated::air::FileResult;
use crate::Vine::Generated::air::HealthCheckRequest;
use crate::Vine::Generated::air::HealthCheckResponse;
use crate::Vine::Generated::air::IndexRequest;
use crate::Vine::Generated::air::IndexResponse;
use crate::Vine::Generated::air::MetricsRequest;
use crate::Vine::Generated::air::MetricsResponse;
use crate::Vine::Generated::air::ResourceLimitsRequest;
use crate::Vine::Generated::air::ResourceLimitsResponse;
use crate::Vine::Generated::air::ResourceUsageRequest;
use crate::Vine::Generated::air::ResourceUsageResponse;
use crate::Vine::Generated::air::RestartRequest;
use crate::Vine::Generated::air::RestartResponse;
use crate::Vine::Generated::air::SearchRequest;
use crate::Vine::Generated::air::SearchResponse;
use crate::Vine::Generated::air::StatusRequest;
use crate::Vine::Generated::air::StatusResponse;
use crate::Vine::Generated::air::UpdateCheckRequest;
use crate::Vine::Generated::air::UpdateCheckResponse;
use crate::Vine::Generated::air::UpdateConfigurationRequest;
use crate::Vine::Generated::air::UpdateConfigurationResponse;
use crate::Vine::Generated::air::air_service_server::AirService;
use crate::Vine::Server::ConnectionMetadata::Struct as ConnectionMetadata;
use crate::Vine::Server::AirVinegRPCService::Struct;

impl Struct {
	/// Reads connection metadata from the request headers, updates
	/// `ActiveConnections` and registers the connection with `AppState`.
	///
	/// # Errors
	///
	/// Returns `tonic::Status::internal` when `AppState::RegisterConnection`
	/// fails.
	async fn TrackConnection<RequestType>(
		&self,

		Request:&tonic::Request<RequestType>,

		_ServiceName:&str,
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
					crate::ApplicationState::ConnectionType::Enum::MountainMain,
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

				crate::ApplicationState::ConnectionType::Enum::MountainMain,
			)
			.await
			|> Internal_Status)?;

		Ok(ConnectionID)
	}
}
