//! # LibraryAir::Vine::Server: Air's Vine gRPC service
//!
//! ## Contract
//!
//! - `AirVinegRPCService`: implements the generated `AirService` trait for the
//!   17 RPCs `authenticate`, `check_for_updates`, `download_file`,
//!   `index_files`, `get_status`, `health_check`, `download_update`,
//!   `apply_update`, `download_stream`, `search_files`, `get_file_info`,
//!   `get_metrics`, `get_resource_usage`, `set_resource_limits`,
//!   `get_configuration`, `update_configuration` and `restart`.
//! - `new(AppState, AuthService, UpdateManager, DownloadManager, FileIndexer)
//!   -> Self`: stores the five `Arc` services and starts with an empty
//!   `ActiveConnections` map.
//! - Refuses invalid request parameters either as a `tonic::Status`
//!   (`invalid_argument`, `failed_precondition`, `not_found`,
//!   `permission_denied`, `unavailable`, `internal`) or as an `Ok` response
//!   carrying `error` (and `success: false` where the response has that field)
//!   (mechanism: `Result` and response fields).
//!
//! ## Limits
//!
//! - `ValidateProtocolVersion` is defined but no RPC calls it; a newer client
//!   protocol version is not rejected.
//! - Only `authenticate` calls `TrackConnection`; the other RPCs neither
//!   register nor update connection metadata.
//! - `PerformRollback` validates and removes the rollback marker only; it does
//!   not restore binaries or configuration.
//! - `download_stream` flushes buffered chunks once they reach 8 MiB and
//!   reports stream failures in the response `error` field instead of a stream
//!   `Status`.
//! - `get_configuration` serves the `grpc`, `authentication`, `updates`,
//!   `downloader`, `indexing`, `logging` and `performance` sections as
//!   snake_case key/value maps; an empty or unknown section returns only
//!   `_grpc_enabled = "true"`, not all sections. `update_configuration` accepts
//!   the same section names plus an empty string, and the delegated
//!   `ApplicationState::UpdateConfiguration` validates, persists and swaps the
//!   live configuration.
//! - `restart` signals `ApplicationState::RequestRestart` for an empty service
//!   and restarts a named service in place (`authentication`/`updates`/
//!   `downloader` stop and restart their background task, `indexing` recovers
//!   the index store); an unknown service name is refused with `success:
//!   false`. The daemon loop owns the graceful shutdown and relaunch.

pub mod AirVinegRPCService;

pub mod ConnectionMetadata;

pub mod MatchURLScheme;

pub mod CalculateChunkChecksum;

pub mod CalculateFileChecksum;

use std::{collections::HashMap, sync::Arc};

use bbtree::BBTreeMap;
use tonic::{Request, Response, Status};
use tokio_stream::StreamExt as TokioStreamExt;
use async_trait::async_trait;

use crate::ApplicationState::ConnectionType::Enum as ConnectionType;
use crate::dev_log;
// Note: Mist is available as a workspace dependency, no extern crate
// needed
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
