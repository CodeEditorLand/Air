//! # LibraryAir::Vine::Server::AirVinegRPCService::New::DetectMIMEType: returns the MIME type for `path`'s extension, or `application/octet-stream` when the extension is unknown

impl ServerAirVinegRPCService {
	/// Returns the MIME type for `path`'s extension, or
	/// `application/octet-stream` when the extension is unknown.
	///
	/// Shared web media types come from `Hosted::MIME` (bare, without the
	/// charset parameter) through the canonical typed classification rows in
	/// `Indexing::Process::ProcessContent::Detect::MIMEClassification`; the
	/// source-language and archive service additions are its `Service` policy
	/// rows.
	pub(super) fn DetectMIMEType(&self, path: &std::path::Path) -> String {
		let Some(Extension) = path.extension().and_then(|e| e.to_str()) else {
			return "application/octet-stream".to_string();
		};

		match crate::Indexing::Process::ProcessContent::Detect::MIMEClassification::Service_Media_Type(
			Extension,
		) {
			Some(MediaType) => MediaType.to_string(),

			None => "application/octet-stream".to_string(),
		}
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
