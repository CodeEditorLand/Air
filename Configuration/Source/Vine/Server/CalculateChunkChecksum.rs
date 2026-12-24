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

/// Returns the hex-encoded SHA-256 of `chunk`.
pub(super) fn Fn(chunk:&[u8]) -> String {
	// sha2 0.11: see note in Indexing/Scan/ScanFile.rs - `hex::encode`
	// substitutes for the removed `LowerHex` impl on the digest output.
	use sha2::{Digest, Sha256};

	let mut hasher = Sha256::new();

	hasher.update(chunk);

	hex::encode(hasher.finalize())
}
