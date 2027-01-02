//! # LibraryAir::Vine::Server::CalculateFileChecksum: returns the hex-encoded SHA-256 of the file at `path`, read in 8192-byte chunks

/// Returns the hex-encoded SHA-256 of the file at `path`, read in 8192-byte
/// chunks.
///
/// # Errors
///
/// Returns `AirError::FileSystem` when the file cannot be opened or read.
pub(super) async fn Fn(path: &std::path::Path) -> Result<String> {
	let mut file = tokio::fs::File::open(path).await.map_err(|e| {
		AirError::FileSystem(format!("Failed to open file for checksum: {}", e))
	})?;

	let mut hasher = Hosted::Digest::Stream::DigestStream::New();

	let mut buffer = vec![0u8; 8192];

	loop {
		let bytes_read = file.read(&mut buffer).await.map_err(|e| {
			AirError::FileSystem(format!(
				"Failed to read file for checksum: {}",
				e
			))
		})?;

		if bytes_read == 0 {
			break;
		}

		hasher.Update(&buffer[..bytes_read]);
	}

	use tokio::io::AsyncReadExt;

	Ok(hasher.Finish())
}

use std::sync::Arc;

use tonic::{Request, Response, Status};
use tokio_stream::StreamExt as TokioStreamExt;
use async_trait::async_trait;

use crate::{
	AirError,
	ApplicationState::{
		ApplicationState::ApplicationStateApplicationState,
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
	Vine::Generated::{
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
	dev_log,
};
