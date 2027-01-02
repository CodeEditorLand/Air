//! # LibraryAir::Vine::Server::AirVinegRPCService::New::ImplAirService::AirService: AirService trait implementation
//!
//! ## Contract
//!
//! - `AirService` holds the single `impl AirService for ServerAirVinegRPCService`.
//!   Every trait method keeps its request signature and delegates the body to
//!   the one-RPC leaf under `Authentication`, `Configuration`, `Download`,
//!   `Indexing`, `Monitoring` or `Updates`; `type DownloadStreamStream` stays
//!   on the trait implementation because Rust requires all items of a trait
//!   implementation in one block.
//! - Request validation, connection tracking, service handle calls, progress
//!   reporting and response construction stay in those leaves.
//!
//! ## Limits
//!
//! - No leaf contains more than one RPC body; changing an RPC contract changes
//!   its leaf alongside this trait implementation.

#[async_trait]
impl AirService for ServerAirVinegRPCService {
	/// Handle authentication requests from Mountain
	async fn authenticate(
		&self,

		Request: Request<AuthenticationRequest>,
	) -> std::result::Result<Response<AuthenticationResponse>, Status> {
		self.Authenticate(Request).await
	}

	/// Handle update check requests from Mountain
	async fn check_for_updates(
		&self,

		request: Request<UpdateCheckRequest>,
	) -> std::result::Result<Response<UpdateCheckResponse>, Status> {
		self.CheckForUpdates(request).await
	}

	/// Handle download requests from Mountain
	async fn download_file(
		&self,

		request: Request<DownloadRequest>,
	) -> std::result::Result<Response<DownloadResponse>, Status> {
		self.DownloadFile(request).await
	}

	/// Handle file indexing requests from Mountain
	async fn index_files(
		&self,

		request: Request<IndexRequest>,
	) -> std::result::Result<Response<IndexResponse>, Status> {
		self.IndexFiles(request).await
	}

	/// Handle status check requests from Mountain
	async fn get_status(
		&self,

		request: Request<StatusRequest>,
	) -> std::result::Result<Response<StatusResponse>, Status> {
		self.GetStatus(request).await
	}

	/// Handle service health check: healthy unless a recorded service is
	/// stopping, stopped or in error.
	async fn health_check(
		&self,

		_request: Request<HealthCheckRequest>,
	) -> std::result::Result<Response<HealthCheckResponse>, Status> {
		self.HealthCheck(_request).await
	}

	// ==================== Phase 2: Update Operations ====================

	/// Handle download update requests
	async fn download_update(
		&self,

		request: Request<DownloadRequest>,
	) -> std::result::Result<Response<DownloadResponse>, Status> {
		self.DownloadUpdate(request).await
	}

	/// Handle apply update requests: verify the staged file, prepare a rollback
	/// marker and trigger graceful shutdown after returning the response.
	async fn apply_update(
		&self,

		request: Request<ApplyUpdateRequest>,
	) -> std::result::Result<Response<ApplyUpdateResponse>, Status> {
		self.ApplyUpdate(request).await
	}

	// ==================== Phase 3: Download Operations ====================

	/// Response stream type used by `download_stream`.
	type DownloadStreamStream = tokio_stream::wrappers::ReceiverStream<
		std::result::Result<air_generated::DownloadStreamResponse, Status>,
	>;

	/// Streams a download to the client, flushing buffered chunks at 8 MiB and
	/// reporting progress and errors in `DownloadStreamResponse`.
	async fn download_stream(
		&self,

		request: Request<DownloadStreamRequest>,
	) -> std::result::Result<Response<Self::DownloadStreamStream>, Status> {
		self.DownloadStream(request).await
	}

	// ==================== Phase 4: Indexing Operations ====================

	/// Handle file search requests
	async fn search_files(
		&self,

		request: Request<SearchRequest>,
	) -> std::result::Result<Response<SearchResponse>, Status> {
		self.SearchFiles(request).await
	}

	/// Handle get file info requests
	async fn get_file_info(
		&self,

		request: Request<FileInfoRequest>,
	) -> std::result::Result<Response<FileInfoResponse>, Status> {
		self.GetFileInfo(request).await
	}

	// ==================== Phase 5: Monitoring & Metrics ====================

	/// Handle get metrics requests
	async fn get_metrics(
		&self,

		request: Request<MetricsRequest>,
	) -> std::result::Result<Response<MetricsResponse>, Status> {
		self.GetMetrics(request).await
	}

	/// Handle get resource usage requests
	async fn get_resource_usage(
		&self,

		request: Request<ResourceUsageRequest>,
	) -> std::result::Result<Response<ResourceUsageResponse>, Status> {
		self.GetResourceUsage(request).await
	}

	/// Handle set resource limits requests
	async fn set_resource_limits(
		&self,

		request: Request<ResourceLimitsRequest>,
	) -> std::result::Result<Response<ResourceLimitsResponse>, Status> {
		self.SetResourceLimits(request).await
	}

	// ==================== Phase 6: Configuration Management
	// ====================

	/// Handle get configuration requests
	async fn get_configuration(
		&self,

		request: Request<ConfigurationRequest>,
	) -> std::result::Result<Response<ConfigurationResponse>, Status> {
		self.GetConfiguration(request).await
	}

	/// Handle update configuration requests
	async fn update_configuration(
		&self,

		request: Request<UpdateConfigurationRequest>,
	) -> std::result::Result<Response<UpdateConfigurationResponse>, Status>
	{
		self.UpdateConfiguration(request).await
	}

	/// Handle a daemon restart request.
	///
	/// An empty `service` signals the daemon loop to shut down and relaunch the
	/// same executable with the same arguments. A named service restarts that
	/// service in place: `authentication`, `updates` and `downloader` stop and
	/// restart their background task, and `indexing` recovers the index store;
	/// an unknown service name is refused with the known names.
	async fn restart(
		&self,

		request: Request<RestartRequest>,
	) -> std::result::Result<Response<RestartResponse>, Status> {
		self.Restart(request).await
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
