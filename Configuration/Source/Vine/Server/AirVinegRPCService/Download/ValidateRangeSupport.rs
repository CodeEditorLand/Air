//! # LibraryAir::Vine::Server::AirVinegRPCService::Download::ValidateRangeSupport: sends a HEAD request and returns `true` only when `accept-ranges` is `bytes`

impl ServerAirVinegRPCService {
	/// Sends a HEAD request and returns `true` only when `accept-ranges` is
	/// `bytes`.
	///
	/// # Errors
	///
	/// Returns `AirError::Network` when the HTTP client cannot be built or the
	/// HEAD request fails.
	pub(in crate::Vine::Server::AirVinegRPCService) async fn ValidateRangeSupport(
		&self,

		url: &str,
	) -> Result<bool> {
		let client =
			crate::HTTP::SecuredClientBuilder::Fn(crate::HTTP::DNSPort::Fn())
				.map_err(|e| {
					crate::AirError::Network(format!(
						"Failed to create HTTP client builder: {}",
						e
					))
				})?
				.timeout(std::time::Duration::from_secs(10))
				.build()
				.map_err(|e| {
					crate::AirError::Network(format!(
						"Failed to create HTTP client for validation: {}",
						e
					))
				})?;

		let response: reqwest::Response =
			client.head(url).send().await.map_err(|e| {
				crate::AirError::Network(format!(
					"Failed to send HEAD request: {}",
					e
				))
			})?;

		// Check if server supports range requests
		let accepts_ranges = response
			.headers()
			.get("accept-ranges")
			.map(|v: &reqwest::header::HeaderValue| {
				v.to_str().unwrap_or("none")
			})
			.unwrap_or("none");

		Ok(accepts_ranges == "bytes")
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
		Server::AirVinegRPCService::ServerAirVinegRPCService,
	},
	dev_log,
};
