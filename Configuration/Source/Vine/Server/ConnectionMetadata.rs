/// Connection metadata tracked for a client connection.
#[derive(Debug, Clone)]
pub(super) struct Struct {

	/// Client identifier from the `client-id` header, or `unknown`.
	pub ClientID:String,

	/// Client version from the `client-version` header, or `unknown`.
	pub ClientVersion:String,

	/// Protocol version from the `protocol-version` header, or `1` when
	/// missing or unparseable.
	pub ProtocolVersion:u32,

	/// Timestamp of the last request in milliseconds since the UNIX epoch.
	pub LastRequestTime:u64,

	/// Request count; inserted at `0` and incremented on each update.
	pub RequestCount:u64,

	/// Connection type; always `ConnectionType::MountainMain` in this file.
	pub ConnectionType:ConnectionType,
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
