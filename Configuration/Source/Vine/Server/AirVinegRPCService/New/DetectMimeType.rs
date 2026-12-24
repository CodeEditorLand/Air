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
use crate::Vine::Server::AirVinegRPCService::Struct;

impl Struct {
	/// Returns the MIME type for `path`'s extension, or
	/// `application/octet-stream` when the extension is unknown.
	fn DetectMimeType(&self, path:&std::path::Path) -> String {
		match path.extension().and_then(|e| e.to_str()) {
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
