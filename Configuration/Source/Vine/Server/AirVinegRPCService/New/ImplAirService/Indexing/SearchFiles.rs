//! # LibraryAir::Vine::Server::AirVinegRPCService::New::ImplAirService::Indexing::SearchFiles: Handle file search requests

impl ServerAirVinegRPCService {
	pub(in crate::Vine::Server::AirVinegRPCService::New::ImplAirService) async fn SearchFiles(
		&self,

		request: Request<SearchRequest>,
	) -> std::result::Result<Response<SearchResponse>, Status> {
		let RequestData = request.into_inner();

		let request_id = RequestData.request_id.clone();

		dev_log!(
			"grpc",
			"[AirVinegRPCService] Search files request: query='{}' in \
			 path='{}'",
			RequestData.query,
			RequestData.path
		);

		// Validate search query
		if RequestData.query.is_empty() {
			return Ok(Response::new(SearchResponse {
				error: "Search query cannot be empty".to_string(),
				request_id,
				results: vec![],
				total_results: 0,
			}));
		}

		// Build a literal, case-insensitive search query for the file indexer
		let path = if RequestData.path.is_empty() {
			None
		} else {
			Some(RequestData.path.clone())
		};

		let _search_path = path.as_deref();

		match self
			.FileIndexer
			.SearchFiles(
				SearchQueryBody {
					case_sensitive: false,
					max_results: RequestData.max_results,
					mode: SearchMode::Literal,
					page: 1,
					query: RequestData.query.clone(),
					regex: None,
					whole_word: false,
				}
				.Into_Row(),
				path,
				None,
			)
			.await
		{
			Ok(search_results) => {
				// Convert from internal SearchResult to proto FileResult
				let mut file_results = Vec::new();

				for r in search_results.Body.results {
					// Create a preview from the first match if available
					let (match_preview, line_number) =
						match r.Body.matches.first() {
							Some(first_match) => {
								(
									first_match.Body.line_content.clone(),
									first_match.Body.line_number,
								)
							},

							None => (String::new(), 0),
						};

					// Get file size from metadata or filesystem
					let size = match self
						.FileIndexer
						.GetFileInfo(r.Body.path.clone())
						.await
					{
						Ok(Some(metadata)) => metadata.Body.size,

						_ => {
							match std::fs::metadata(&r.Body.path) {
								Ok(file_metadata) => file_metadata.len(),

								_ => 0,
							}
						},
					};

					file_results.push(FileResult {
						line_number,
						match_preview,
						path: r.Body.path,
						size,
					});
				}

				dev_log!(
					"grpc",
					"[AirVinegRPCService] Search completed: {} results found",
					file_results.len()
				);

				let result_count = file_results.len();

				Ok(Response::new(SearchResponse {
					error: String::new(),
					request_id,
					results: file_results,
					total_results: result_count as u32,
				}))
			},

			Err(e) => {
				dev_log!(
					"grpc",
					"error: [AirVinegRPCService] Search failed: {}",
					e
				);

				Ok(Response::new(SearchResponse {
					error: e.to_string(),
					request_id,
					results: vec![],
					total_results: 0,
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
