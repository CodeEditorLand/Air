impl Struct {
	/// Returns the MIME type for `path`'s extension, or
	/// `application/octet-stream` when the extension is unknown.
	pub(super) fn DetectMIMEType(&self, path:&std::path::Path) -> String {
		match path
			.extension()
			.and_then(|e| e.to_str())
			.map(str::to_ascii_lowercase)
			.as_deref()
		{
			Some("rs") => "text/x-rust".to_string(),

			Some("ts") => "application/typescript".to_string(),

			Some("js") => "application/javascript".to_string(),

			Some("json") => "application/json".to_string(),

			Some("toml") => "application/toml".to_string(),

			Some("md") => "text/markdown".to_string(),

			Some("txt") => "text/plain".to_string(),

			Some("yaml") | Some("yml") => "application/x-yaml".to_string(),

			Some("html") => "text/html".to_string(),

			Some("css") => "text/css".to_string(),

			Some("xml") => "application/xml".to_string(),

			Some("png") => "image/png".to_string(),

			Some("jpg") | Some("jpeg") => "image/jpeg".to_string(),

			Some("gif") => "image/gif".to_string(),

			Some("svg") => "image/svg+xml".to_string(),

			Some("pdf") => "application/pdf".to_string(),

			Some("zip") => "application/zip".to_string(),

			Some("tar") | Some("gz") => "application/x-tar".to_string(),

			Some("proto") => "application/x-protobuf".to_string(),

			_ => "application/octet-stream".to_string(),
		}
	}
}

use std::{collections::HashMap, sync::Arc};

use bbtree::BBTreeMap;
use tonic::{Request, Response, Status};
use tokio_stream::StreamExt as TokioStreamExt;
use async_trait::async_trait;

use crate::{
	AirError,
	ApplicationState::{
		ConnectionType::Enum as ConnectionType,
		ServiceStatus::Enum as ServiceStatus,
	},
	Authentication::AuthenticationService::Struct as AuthenticationService,
	Downloader::DownloadManager::Struct as DownloadManager,
	Indexing::{
		FileIndexer::FileIndexer::Struct as FileIndexer,
		Store::QueryIndex::Max::{
			SearchMode::Enum as SearchMode,
			SearchQuery::Struct as SearchQuery,
		},
	},
	Result,
	Updates::Manager::UpdateManager::Struct as UpdateManager,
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
		Server::AirVinegRPCService::Struct,
	},
	dev_log,
};
