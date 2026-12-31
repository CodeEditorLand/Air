impl ServerAirVinegRPCService {
	/// Returns the MIME type for `path`'s extension, or
	/// `application/octet-stream` when the extension is unknown.
	///
	/// Shared web media types come from `Hosted::MIME` (bare, without the
	/// charset parameter); source-language and archive types that only the
	/// Air file service publishes stay local.
	pub(super) fn DetectMIMEType(&self, path:&std::path::Path) -> String {
		let Some(Extension) = path.extension().and_then(|e| e.to_str()) else {
			return "application/octet-stream".to_string();
		};

		if let Some(MediaType) = Hosted::MIME::FromExtension::Fn(Extension) {
			return Hosted::MIME::Bare::Fn(MediaType).to_string();
		}

		match Extension.to_ascii_lowercase().as_str() {
			"rs" => "text/x-rust".to_string(),

			"ts" => "application/typescript".to_string(),

			"toml" => "application/toml".to_string(),

			"yaml" | "yml" => "application/x-yaml".to_string(),

			"pdf" => "application/pdf".to_string(),

			"zip" => "application/zip".to_string(),

			"tar" | "gz" => "application/x-tar".to_string(),

			"proto" => "application/x-protobuf".to_string(),

			_ => "application/octet-stream".to_string(),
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
			SearchQuery::MaxSearchQuery as SearchQuery,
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
