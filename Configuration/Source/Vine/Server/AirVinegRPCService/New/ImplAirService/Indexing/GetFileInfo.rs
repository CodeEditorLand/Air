//! # LibraryAir::Vine::Server::AirVinegRPCService::New::ImplAirService::Indexing::GetFileInfo: Handle get file info requests

impl ServerAirVinegRPCService {
	pub(in crate::Vine::Server::AirVinegRPCService::New::ImplAirService) async fn GetFileInfo(
		&self,

		request: Request<FileInfoRequest>,
	) -> std::result::Result<Response<FileInfoResponse>, Status> {
		let RequestData = request.into_inner();

		let request_id = RequestData.request_id.clone();

		dev_log!(
			"grpc",
			"[AirVinegRPCService] Get file info request: {}",
			RequestData.path
		);

		// Validate path
		if RequestData.path.is_empty() {
			return Ok(Response::new(FileInfoResponse {
				checksum: String::new(),
				error: "Path cannot be empty".to_string(),
				exists: false,
				mime_type: String::new(),
				modified_time: 0,
				request_id,
				size: 0,
			}));
		}

		let path = Path::new(&RequestData.path);

		if !path.exists() {
			return Ok(Response::new(FileInfoResponse {
				checksum: String::new(),
				error: String::new(),
				exists: false,
				mime_type: String::new(),
				modified_time: 0,
				request_id,
				size: 0, // File not found is not an error
			}));
		}

		// Get file metadata
		use std::path::Path;

		// Get file metadata using std::fs
		match std::fs::metadata(path) {
			Ok(metadata) => {
				let modified_time = metadata
					.modified()
					.ok()
					.map(|Time| Hosted::Time::Unix_Millis::Fn(Time) / 1000)
					.unwrap_or(0);

				// Detect MIME type
				let mime_type = self.DetectMIMEType(path);

				// Calculate the SHA-256 file checksum for this request
				let checksum =
					CalculateFileChecksum(path).await.unwrap_or_else(|e| {
						dev_log!(
							"grpc",
							"warn: [AirVinegRPCService] Failed to calculate \
							 checksum: {}",
							e
						);

						String::new()
					});

				Ok(Response::new(FileInfoResponse {
					checksum,
					error: String::new(),
					exists: true,
					mime_type,
					modified_time,
					request_id,
					size: metadata.len(),
				}))
			},

			Err(e) => {
				dev_log!(
					"grpc",
					"error: [AirVinegRPCService] Failed to get file metadata: \
					 {}",
					e
				);

				Ok(Response::new(FileInfoResponse {
					checksum: String::new(),
					error: e.to_string(),
					exists: false,
					mime_type: String::new(),
					modified_time: 0,
					request_id,
					size: 0,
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
