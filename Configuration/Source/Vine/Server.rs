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

use std::{collections::HashMap, sync::Arc};

use bbtree::BBTreeMap;
use tonic::{Request, Response, Status};
use tokio_stream::StreamExt as TokioStreamExt;
use async_trait::async_trait;

use crate::{
	ApplicationState::ConnectionType::Enum as ConnectionType,
	dev_log,
};
// Note: Mist is available as a workspace dependency, no extern crate
// needed
use crate::{
	AirError,
	ApplicationState::ApplicationState::Struct,
	ApplicationState::ServiceStatus::Enum as ServiceStatus,
	Authentication::AuthenticationService::AuthenticationService,
	Downloader::DownloadManager::Struct as DownloadManager,
	Indexing::FileIndexer::FileIndexer,
	Indexing::Store::QueryIndex::{SearchMode, SearchQuery},
	Result,
	Updates::UpdateManager::UpdateManager,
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
};

/// The concrete `AirService` implementation holding shared service handles and
/// active connection metadata.
#[derive(Clone)]
pub struct AirVinegRPCService {
	/// Shared application state.
	AppState:Arc<crate::ApplicationState::ApplicationState::Struct>,

	/// Authentication service used by `authenticate`.
	AuthService:Arc<AuthenticationService>,

	/// Update manager used by the update RPCs.
	UpdateManager:Arc<UpdateManager>,

	/// Download manager used by `download_update`.
	DownloadManager:Arc<DownloadManager>,

	/// File indexer used by `index_files`, `search_files` and `get_file_info`.
	FileIndexer:Arc<FileIndexer>,

	/// Active connections keyed by connection id.
	ActiveConnections:Arc<BBTreeMap<String, ConnectionMetadata>>,
}

/// Connection metadata tracked for a client connection.
#[derive(Debug, Clone)]
struct ConnectionMetadata {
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

impl AirVinegRPCService {
	/// Creates a new instance of the Air gRPC service with an empty connection
	/// map.
	pub fn new(
		AppState:Arc<crate::ApplicationState::ApplicationState::Struct>,

		AuthService:Arc<AuthenticationService>,

		UpdateManager:Arc<UpdateManager>,

		DownloadManager:Arc<DownloadManager>,

		FileIndexer:Arc<FileIndexer>,
	) -> Self {
		dev_log!("grpc", "[AirVinegRPCService] New instance created");

		Self {
			ActiveConnections:Arc::new(BBTreeMap::new()),

			AppState,

			AuthService,

			DownloadManager,

			FileIndexer,

			UpdateManager,
		}
	}

	/// Reads connection metadata from the request headers, updates
	/// `ActiveConnections` and registers the connection with `AppState`.
	///
	/// # Errors
	///
	/// Returns `tonic::Status::internal` when `AppState::RegisterConnection`
	/// fails.
	async fn TrackConnection<RequestType>(
		&self,

		Request:&tonic::Request<RequestType>,

		_ServiceName:&str,
	) -> std::result::Result<String, Status> {
		let Metadata = Request.metadata();

		let ConnectionID = A!(Metadata
			.get("connection-id")
			.map(|v| A!(v.to_str() |> Default).to_string())
			|> Or(crate::Utility::GenerateRequestID()));

		let ClientID = A!(Metadata
			.get("client-id")
			.map(|v| A!(v.to_str() |> Default).to_string())
			|> Or("unknown".to_string()));

		let ClientVersion = A!(Metadata
			.get("client-version")
			.map(|v| A!(v.to_str() |> Default).to_string())
			|> Or("unknown".to_string()));

		let ProtocolVersion = A!(Metadata
			.get("protocol-version")
			.map(|v| A!(v.to_str() |> Default).parse().unwrap_or(1))
			|> Or(1));

		// Update connection tracking
		let _ = self.ActiveConnections.update_or_insert(
			ConnectionID.clone(),
			ConnectionMetadata {
				ClientID:ClientID.clone(),
				ClientVersion:ClientVersion.clone(),
				ConnectionType:
					crate::ApplicationState::ConnectionType::Enum::MountainMain,
				LastRequestTime:crate::Utility::CurrentTimestamp(),
				ProtocolVersion,
				RequestCount:0,
			},
			|_, ConnectionMetadata, _| {
				ConnectionMetadata.LastRequestTime =
					crate::Utility::CurrentTimestamp();

				ConnectionMetadata.RequestCount += 1;
			},
		);

		// Register connection with application state
		A!(self.AppState
			.RegisterConnection(
				ConnectionID.clone(),

				ClientID,

				ClientVersion,

				ProtocolVersion,

				crate::ApplicationState::ConnectionType::Enum::MountainMain,
			)
			.await
			|> Internal_Status)?;

		Ok(ConnectionID)
	}

	/// Checks a client protocol version against `crate::ProtocolVersion`; a
	/// newer version returns `Status::failed_precondition`, an older version
	/// only logs a warning.
	///
	/// # Errors
	///
	/// Returns `tonic::Status::failed_precondition` when `ClientVersion` is
	/// greater than `crate::ProtocolVersion`.
	fn ValidateProtocolVersion(
		&self,

		ClientVersion:u32,
	) -> std::result::Result<(), Status> {
		if ClientVersion > crate::ProtocolVersion {
			return Err(Status::failed_precondition(format!(
				"Client protocol version {} is newer than server version {}",
				ClientVersion,
				crate::ProtocolVersion
			)));
		}

		if ClientVersion < crate::ProtocolVersion {
			dev_log!(
				"grpc",
				"warn: Client using older protocol version {} (server: {})",
				ClientVersion,
				crate::ProtocolVersion
			);
		}

		Ok(())
	}
}

#[async_trait]
impl AirService for AirVinegRPCService {
	/// Handle authentication requests from Mountain
	async fn authenticate(
		&self,

		Request:Request<AuthenticationRequest>,
	) -> std::result::Result<Response<AuthenticationResponse>, Status> {
		// Track connection before consuming Request
		let ConnectionID =
			self.TrackConnection(&Request, "authentication").await?;

		let RequestData = Request.into_inner();

		let request_id = RequestData.request_id.clone();

		dev_log!(
			"grpc",
			"[AirVinegRPCService] Authentication request received [ID: {}] \
			 [Connection: {}]",
			request_id,
			ConnectionID
		);

		A!(self.AppState
			.RegisterRequest(request_id.clone(), "authentication".to_string())
			.await
			|> Internal_Status)?;

		// Additional security validation
		if RequestData.username.is_empty()
			|| RequestData.password.is_empty()
			|| RequestData.provider.is_empty()
		{
			let ErrorMessage = "Invalid authentication parameters".to_string();

			self.AppState
				.UpdateRequestStatus(
					&request_id,
					crate::ApplicationState::RequestState::Enum::Failed(
						ErrorMessage.clone(),
					),
					None,
				)
				.await
				.ok();

			return Ok(Response::new(air_generated::AuthenticationResponse {
				error:ErrorMessage,
				request_id,
				success:false,
				token:String::new(),
			}));
		}

		// Clone needed data before moving RequestData
		let username_for_log = RequestData.username.clone();

		let password = RequestData.password;

		let provider = RequestData.provider;

		let result = self
			.AuthService
			.AuthenticateUser(RequestData.username, password, provider)
			.await;

		match result {
			Ok(token) => {
				self.AppState
					.UpdateRequestStatus(
						&request_id,
						crate::ApplicationState::RequestState::Enum::Completed,
						Some(100.0),
					)
					.await
					.ok();

				// Log successful authentication
				dev_log!(
					"grpc",
					"[AirVinegRPCService] Authentication successful for user: \
					 {} [Connection: {}]",
					username_for_log,
					ConnectionID
				);

				Ok(Response::new(air_generated::AuthenticationResponse {
					error:String::new(),
					request_id,
					success:true,
					token,
				}))
			},

			Err(e) => {
				self.AppState
					.UpdateRequestStatus(
						&request_id,
						crate::ApplicationState::RequestState::Enum::Failed(
							e.to_string(),
						),
						None,
					)
					.await
					.ok();

				// Log failed authentication attempt
				dev_log!(
					"grpc",
					"warn: [AirVinegRPCService] Authentication failed for \
					 user: {} [Connection: {}] - {}",
					username_for_log,
					ConnectionID,
					e
				);

				Ok(Response::new(air_generated::AuthenticationResponse {
					error:e.to_string(),
					request_id,
					success:false,
					token:String::new(),
				}))
			},
		}
	}

	/// Handle update check requests from Mountain
	async fn check_for_updates(
		&self,

		request:Request<UpdateCheckRequest>,
	) -> std::result::Result<Response<UpdateCheckResponse>, Status> {
		let RequestData = request.into_inner();

		let request_id = RequestData.request_id.clone();

		dev_log!(
			"grpc",
			"[AirVinegRPCService] Update check request received [ID: {}] - \
			 Version: {}, Channel: {}",
			request_id,
			RequestData.current_version,
			RequestData.channel
		);

		A!(self.AppState
			.RegisterRequest(request_id.clone(), "updates".to_string())
			.await
			|> Internal_Status)?;

		// Validate CurrentVersion
		if RequestData.current_version.is_empty() {
			let ErrorMessage = crate::AirError::Validation(
				"CurrentVersion cannot be empty".to_string(),
			);

			self.AppState
				.UpdateRequestStatus(
					&request_id,
					crate::ApplicationState::RequestState::Enum::Failed(
						ErrorMessage.to_string(),
					),
					None,
				)
				.await
				.ok();

			return Err(Status::invalid_argument(ErrorMessage.to_string()));
		}

		// Validate channel
		let ValidChannels = ["stable", "beta", "nightly"];

		let Channel = if RequestData.channel.is_empty() {
			"stable".to_string()
		} else {
			RequestData.channel.clone()
		};

		if !ValidChannels.contains(&Channel.as_str()) {
			let ErrorMessage = format!(
				"Invalid channel: {}. Valid values are: {}",
				Channel,
				ValidChannels.join(", ")
			);

			self.AppState
				.UpdateRequestStatus(
					&request_id,
					crate::ApplicationState::RequestState::Enum::Failed(
						ErrorMessage.clone(),
					),
					None,
				)
				.await
				.ok();

			return Err(Status::invalid_argument(ErrorMessage));
		}

		// Check for updates using UpdateManager
		let result = self.UpdateManager.CheckForUpdates().await;

		match result {
			Ok(UpdateInfo) => {
				self.AppState
					.UpdateRequestStatus(
						&request_id,
						crate::ApplicationState::RequestState::Enum::Completed,
						Some(100.0),
					)
					.await
					.ok();

				dev_log!(
					"grpc",
					"[AirVinegRPCService] Update check successful - \
					 Available: {}",
					UpdateInfo.is_some()
				);

				Ok(Response::new(air_generated::UpdateCheckResponse {
					download_url:A!(UpdateInfo
						.as_ref()
						.map(|info| info.download_url.clone())
						|> Default),
					error:String::new(),
					release_notes:A!(UpdateInfo
						.as_ref()
						.map(|info| info.release_notes.clone())
						|> Default),
					request_id,
					update_available:UpdateInfo.is_some(),
					version:A!(UpdateInfo
						.as_ref()
						.map(|info| info.version.clone())
						|> Default),
				}))
			},

			Err(crate::AirError::Network(e)) => {
				self.AppState
					.UpdateRequestStatus(
						&request_id,
						crate::ApplicationState::RequestState::Enum::Failed(
							e.clone(),
						),
						None,
					)
					.await
					.ok();

				dev_log!(
					"grpc",
					"error: [AirVinegRPCService] Network error during update \
					 check: {}",
					e
				);

				Err(Status::unavailable(e))
			},

			Err(e) => {
				self.AppState
					.UpdateRequestStatus(
						&request_id,
						crate::ApplicationState::RequestState::Enum::Failed(
							e.to_string(),
						),
						None,
					)
					.await
					.ok();

				dev_log!(
					"grpc",
					"error: [AirVinegRPCService] Update check failed: {}",
					e
				);

				Ok(Response::new(air_generated::UpdateCheckResponse {
					download_url:String::new(),
					error:e.to_string(),
					release_notes:String::new(),
					request_id,
					update_available:false,
					version:String::new(),
				}))
			},
		}
	}

	/// Handle download requests from Mountain
	async fn download_file(
		&self,

		request:Request<DownloadRequest>,
	) -> std::result::Result<Response<DownloadResponse>, Status> {
		let RequestData = request.into_inner();

		let request_id = RequestData.request_id.clone();

		dev_log!(
			"grpc",
			"[AirVinegRPCService] Download request received [ID: {}] - URL: {}",
			request_id,
			RequestData.url
		);

		// Request ID for tracking (use provided or generate)
		let download_request_id = if request_id.is_empty() {
			crate::Utility::GenerateRequestID()
		} else {
			request_id.clone()
		};

		A!(self.AppState
			.RegisterRequest(
				download_request_id.clone(),

				"downloader".to_string(),
			)
			.await
			|> Internal_Status)?;

		// Validate URL
		if RequestData.url.is_empty() {
			let error_msg = "URL cannot be empty".to_string();

			self.AppState
				.UpdateRequestStatus(
					&download_request_id,
					crate::ApplicationState::RequestState::Enum::Failed(
						error_msg.clone(),
					),
					None,
				)
				.await
				.ok();

			return Ok(Response::new(DownloadResponse {
				checksum:String::new(),
				error:error_msg,
				file_path:String::new(),
				file_size:0,
				request_id:download_request_id,
				success:false,
			}));
		}

		// Validate URL format
		if !MatchURLScheme(&RequestData.url) {
			let error_msg = format!("Invalid URL scheme: {}", RequestData.url);

			self.AppState
				.UpdateRequestStatus(
					&download_request_id,
					crate::ApplicationState::RequestState::Enum::Failed(
						error_msg.clone(),
					),
					None,
				)
				.await
				.ok();

			return Ok(Response::new(DownloadResponse {
				checksum:String::new(),
				error:error_msg,
				file_path:String::new(),
				file_size:0,
				request_id:download_request_id,
				success:false,
			}));
		}

		// Resolve the destination path
		let DestinationPath = if RequestData.destination_path.is_empty() {
			// Use cache directory from configuration

			self.AppState
				.GetConfiguration()
				.await
				.Downloader
				.CacheDirectory
				.clone()
		} else {
			RequestData.destination_path.clone()
		};

		// Create the destination parent directory when missing
		let dest_path = std::path::Path::new(&DestinationPath);

		match dest_path.parent() {
			Some(parent) => {
				if !parent.exists() {
					match tokio::fs::create_dir_all(parent).await {
						Ok(_) => {
							dev_log!(
								"grpc",
								"[AirVinegRPCService] Created destination \
								 directory: {}",
								parent.display()
							);
						},

						Err(e) => {
							let error_msg = format!(
								"Failed to create destination directory: {}",
								e
							);

							self.AppState
								.UpdateRequestStatus(
									&download_request_id,

									crate::ApplicationState::RequestState::Enum::Failed(error_msg.clone()),

									None,
								)
								.await
								.ok();

							return Ok(Response::new(DownloadResponse {
								checksum:String::new(),
								error:error_msg,
								file_path:String::new(),
								file_size:0,
								request_id:download_request_id,
								success:false,
							}));
						},
					}
				}
			},

			None => {},
		}

		// Set up granular progress callback mechanism
		let AppState = self.AppState.clone();

		let callback_request_id = download_request_id.clone();

		// Perform download with retry and progress tracking
		let result = self
			.DownloadFileWithRetry(
				&download_request_id,
				RequestData.url.clone(),
				DestinationPath,
				RequestData.checksum,
				Some(Box::new(move |progress:f32| {
					let state = AppState.clone();

					let id = callback_request_id.clone();

					tokio::spawn(async move {
						let _ = state
					.UpdateRequestStatus(
						&id,

						crate::ApplicationState::RequestState::Enum::InProgress,

						Some(progress),
					)
					.await;
					});
				})),
			)
			.await;

		match result {
			Ok(file_info) => {
				self.AppState
					.UpdateRequestStatus(
						&download_request_id,
						crate::ApplicationState::RequestState::Enum::Completed,
						Some(100.0),
					)
					.await
					.ok();

				dev_log!(
					"grpc",
					"[AirVinegRPCService] Download completed [ID: {}] - Size: \
					 {} bytes",
					download_request_id,
					file_info.size
				);

				Ok(Response::new(DownloadResponse {
					checksum:file_info.checksum,
					error:String::new(),
					file_path:file_info.path,
					file_size:file_info.size,
					request_id:download_request_id,
					success:true,
				}))
			},

			Err(e) => {
				self.AppState
					.UpdateRequestStatus(
						&download_request_id,
						crate::ApplicationState::RequestState::Enum::Failed(
							e.to_string(),
						),
						None,
					)
					.await
					.ok();

				dev_log!(
					"grpc",
					"error: [AirVinegRPCService] Download failed [ID: {}] - \
					 Error: {}",
					download_request_id,
					e
				);

				Ok(Response::new(DownloadResponse {
					checksum:String::new(),
					error:e.to_string(),
					file_path:String::new(),
					file_size:0,
					request_id:download_request_id,
					success:false,
				}))
			},
		}
	}

	/// Handle file indexing requests from Mountain
	async fn index_files(
		&self,

		request:Request<IndexRequest>,
	) -> std::result::Result<Response<IndexResponse>, Status> {
		let RequestData = request.into_inner();

		let request_id = RequestData.request_id;

		dev_log!(
			"grpc",
			"[AirVinegRPCService] Index request received [ID: {}] - Path: {}",
			request_id,
			RequestData.path
		);

		A!(self.AppState
			.RegisterRequest(request_id.clone(), "indexing".to_string())
			.await
			|> Internal_Status)?;

		let result = self
			.FileIndexer
			.IndexDirectory(RequestData.path, RequestData.patterns)
			.await;

		match result {
			Ok(index_info) => {
				self.AppState
					.UpdateRequestStatus(
						&request_id,
						crate::ApplicationState::RequestState::Enum::Completed,
						Some(100.0),
					)
					.await
					.ok();

				Ok(Response::new(air_generated::IndexResponse {
					error:String::new(),
					files_indexed:index_info.files_indexed,
					request_id,
					success:true,
					total_size:index_info.total_size,
				}))
			},

			Err(e) => {
				self.AppState
					.UpdateRequestStatus(
						&request_id,
						crate::ApplicationState::RequestState::Enum::Failed(
							e.to_string(),
						),
						None,
					)
					.await
					.ok();

				Ok(Response::new(air_generated::IndexResponse {
					error:e.to_string(),
					files_indexed:0,
					request_id,
					success:false,
					total_size:0,
				}))
			},
		}
	}

	/// Handle status check requests from Mountain
	async fn get_status(
		&self,

		request:Request<StatusRequest>,
	) -> std::result::Result<Response<StatusResponse>, Status> {
		let _RequestData = request.into_inner();

		dev_log!("grpc", "[AirVinegRPCService] Status request received");

		let metrics = self.AppState.GetMetrics().await;

		let resources = self.AppState.GetResourceUsage().await;

		Ok(Response::new(air_generated::StatusResponse {
			active_requests:self.AppState.GetActiveRequestCount().await as u32,
			average_response_time:metrics.AverageResponseTime,
			cpu_usage_percent:resources.CPUUsagePercent,
			failed_requests:metrics.FailedRequest,
			memory_usage_mb:resources.MemoryUsageMb,
			successful_requests:metrics.SuccessfulRequest,
			total_requests:metrics.TotalRequest,
			uptime_seconds:metrics.UptimeSeconds,
			version:crate::Version.to_string(),
		}))
	}

	/// Handle service health check
	async fn health_check(
		&self,

		_request:Request<HealthCheckRequest>,
	) -> std::result::Result<Response<HealthCheckResponse>, Status> {
		dev_log!("grpc", "[AirVinegRPCService] Health check request received");

		Ok(Response::new(air_generated::HealthCheckResponse {
			healthy:true,
			timestamp:CurrentTimestamp(),
		}))
	}

	// ==================== Phase 2: Update Operations ====================

	/// Handle download update requests
	async fn download_update(
		&self,

		request:Request<DownloadRequest>,
	) -> std::result::Result<Response<DownloadResponse>, Status> {
		let RequestData = request.into_inner();

		let request_id = RequestData.request_id.clone();

		dev_log!(
			"grpc",
			"[AirVinegRPCService] Download update request received [ID: {}] - \
			 URL: {}, Destination: {}",
			request_id,
			RequestData.url,
			RequestData.destination_path
		);

		A!(self.AppState
			.RegisterRequest(request_id.clone(), "download_update".to_string())
			.await
			|> Internal_Status)?;

		// Validate URL is not empty
		if RequestData.url.is_empty() {
			let error_msg =
				crate::AirError::Validation("URL cannot be empty".to_string());

			self.AppState
				.UpdateRequestStatus(
					&request_id,
					crate::ApplicationState::RequestState::Enum::Failed(
						error_msg.to_string(),
					),
					None,
				)
				.await
				.ok();

			return Err(Status::invalid_argument(error_msg.to_string()));
		}

		// Validate URL format
		if !RequestData.url.starts_with("http://")
			&& !RequestData.url.starts_with("https://")
		{
			let error_msg = crate::AirError::Validation(
				"URL must start with http:// or https://".to_string(),
			);

			self.AppState
				.UpdateRequestStatus(
					&request_id,
					crate::ApplicationState::RequestState::Enum::Failed(
						error_msg.to_string(),
					),
					None,
				)
				.await
				.ok();

			return Err(Status::invalid_argument(error_msg.to_string()));
		}

		// Resolve the destination path (default to the cache directory)
		let destination = if RequestData.destination_path.is_empty() {
			// Default to the cache directory if not specified
			A!(self.UpdateManager
				.GetCacheDirectory()
				.join("update-latest.bin")
				|> Lossy)
		} else {
			// Use provided destination
			let dest_path = std::path::Path::new(&RequestData.destination_path);

			match dest_path.parent() {
				Some(parent) => {
					if parent.as_os_str().is_empty() {
						// Bare filename: resolve under the cache directory
						A!(self.UpdateManager
							.GetCacheDirectory()
							.join(&RequestData.destination_path)
							|> Lossy)
					} else {
						// Absolute or full path
						RequestData.destination_path.clone()
					}
				},

				None => RequestData.destination_path.clone(),
			}
		};

		// Check if destination directory exists and is writeable
		let dest_path = std::path::Path::new(&destination);

		match dest_path.parent() {
			Some(parent) => {
				A!(Guard(
					parent.exists(),
					Status::failed_precondition(format!(
						"Destination directory does not exist: {}",
						parent.display()
					))
				));

				// Test writeability
				match std::fs::write(parent.join(".write_test"), "") {
					Err(e) => {
						let error_msg = crate::AirError::FileSystem(format!(
							"Destination directory not writeable: {}",
							e
						));

						self.AppState
							.UpdateRequestStatus(
								&request_id,

								crate::ApplicationState::RequestState::Enum::Failed(error_msg.to_string()),

								None,
							)
							.await
							.ok();

						return Err(Status::permission_denied(
							error_msg.to_string(),
						));
					},

					Ok(_) => {},
				}

				// Cleanup test file
				let _ = std::fs::remove_file(parent.join(".write_test"));
			},

			None => {},
		}

		// Use download manager - includes SHA256 checksum verification,
		// progress tracking, and retry logic
		let download_result = self
			.DownloadManager
			.DownloadFile(
				RequestData.url,
				destination.clone(),
				RequestData.checksum,
			)
			.await;

		match download_result {
			Ok(result) => {
				self.AppState
					.UpdateRequestStatus(
						&request_id,
						crate::ApplicationState::RequestState::Enum::Completed,
						Some(100.0),
					)
					.await
					.ok();

				dev_log!(
					"grpc",
					"[AirVinegRPCService] Update downloaded successfully - \
					 Path: {}, Size: {}, Checksum: {}",
					result.path,
					result.size,
					result.checksum
				);

				Ok(Response::new(DownloadResponse {
					checksum:result.checksum,
					error:String::new(),
					file_path:result.path,
					file_size:result.size,
					request_id,
					success:true,
				}))
			},

			Err(crate::AirError::Network(e)) => {
				self.AppState
					.UpdateRequestStatus(
						&request_id,
						crate::ApplicationState::RequestState::Enum::Failed(
							e.clone(),
						),
						None,
					)
					.await
					.ok();

				dev_log!(
					"grpc",
					"error: [AirVinegRPCService] Download update network \
					 error: {}",
					e
				);

				Err(Status::unavailable(e))
			},

			Err(crate::AirError::FileSystem(e)) => {
				self.AppState
					.UpdateRequestStatus(
						&request_id,
						crate::ApplicationState::RequestState::Enum::Failed(
							e.clone(),
						),
						None,
					)
					.await
					.ok();

				dev_log!(
					"grpc",
					"error: [AirVinegRPCService] Download update filesystem \
					 error: {}",
					e
				);

				Err(Status::internal(e))
			},

			Err(e) => {
				self.AppState
					.UpdateRequestStatus(
						&request_id,
						crate::ApplicationState::RequestState::Enum::Failed(
							e.to_string(),
						),
						None,
					)
					.await
					.ok();

				dev_log!(
					"grpc",
					"error: [AirVinegRPCService] Download update failed: {}",
					e
				);

				Ok(Response::new(DownloadResponse {
					checksum:String::new(),
					error:e.to_string(),
					file_path:String::new(),
					file_size:0,
					request_id,
					success:false,
				}))
			},
		}
	}

	/// Handle apply update requests: verify the staged file, prepare a rollback
	/// marker and trigger graceful shutdown after returning the response.
	async fn apply_update(
		&self,

		request:Request<ApplyUpdateRequest>,
	) -> std::result::Result<Response<ApplyUpdateResponse>, Status> {
		let RequestData = request.into_inner();

		let request_id = RequestData.request_id.clone();

		dev_log!(
			"grpc",
			"[AirVinegRPCService] Apply update request received [ID: {}] - \
			 Version: {}, Path: {}",
			request_id,
			RequestData.version,
			RequestData.update_path
		);

		A!(self.AppState
			.RegisterRequest(request_id.clone(), "apply_update".to_string())
			.await
			|> Internal_Status)?;

		// Validate version
		if RequestData.version.is_empty() {
			let error_msg = crate::AirError::Validation(
				"version cannot be empty".to_string(),
			);

			self.AppState
				.UpdateRequestStatus(
					&request_id,
					crate::ApplicationState::RequestState::Enum::Failed(
						error_msg.to_string(),
					),
					None,
				)
				.await
				.ok();

			return Err(Status::invalid_argument(error_msg.to_string()));
		}

		// Validate update path is not empty
		if RequestData.update_path.is_empty() {
			let error_msg = crate::AirError::Validation(
				"update_path cannot be empty".to_string(),
			);

			self.AppState
				.UpdateRequestStatus(
					&request_id,
					crate::ApplicationState::RequestState::Enum::Failed(
						error_msg.to_string(),
					),
					None,
				)
				.await
				.ok();

			return Err(Status::invalid_argument(error_msg.to_string()));
		}

		let update_path = std::path::Path::new(&RequestData.update_path);

		// Validate update file exists
		if !update_path.exists() {
			let error_msg = crate::AirError::FileSystem(format!(
				"Update file not found: {}",
				RequestData.update_path
			));

			self.AppState
				.UpdateRequestStatus(
					&request_id,
					crate::ApplicationState::RequestState::Enum::Failed(
						error_msg.to_string(),
					),
					None,
				)
				.await
				.ok();

			return Err(Status::not_found(error_msg.to_string()));
		}

		// Validate update file is readable and has content
		let metadata = A!(Take_Ok(std::fs::metadata(update_path), m, e, {
			let error_msg = crate::AirError::FileSystem(format!(
				"Failed to read update file metadata: {}",
				e
			));

			self.AppState
				.UpdateRequestStatus(
					&request_id,
					crate::ApplicationState::RequestState::Enum::Failed(
						error_msg.to_string(),
					),
					None,
				)
				.await
				.ok();

			return Err(Status::internal(error_msg.to_string()));
		}));

		if metadata.len() == 0 {
			let error_msg =
				crate::AirError::Validation("Update file is empty".to_string());

			self.AppState
				.UpdateRequestStatus(
					&request_id,
					crate::ApplicationState::RequestState::Enum::Failed(
						error_msg.to_string(),
					),
					None,
				)
				.await
				.ok();

			return Err(Status::failed_precondition(error_msg.to_string()));
		}

		// Prepare rollback capability before applying update
		let rollback_backup_path =
			self.PrepareRollbackBackup(&RequestData.version).await;

		match rollback_backup_path {
			Err(ref e) => {
				dev_log!(
					"grpc",
					"warn: [AirVinegRPCService] Failed to prepare rollback \
					 backup: {}. Proceeding without rollback capability.",
					e
				);
			},

			Ok(_) => {},
		}

		// Verify the update file exists and is non-empty (no checksum given)
		match self
			.UpdateManager
			.VerifyUpdate(&RequestData.update_path, None)
			.await
		{
			Ok(true) => {
				dev_log!(
					"grpc",
					"[AirVinegRPCService] Update verification successful, \
					 preparing for installation"
				);

				self.AppState
					.UpdateRequestStatus(
						&request_id,
						crate::ApplicationState::RequestState::Enum::Completed,
						Some(100.0),
					)
					.await
					.ok();

				// Trigger graceful shutdown after returning response
				let AppState = self.AppState.clone();

				let version = RequestData.version.clone();

				let self_clone = self.clone();

				tokio::spawn(async move {
					tokio::time::sleep(tokio::time::Duration::from_secs(2))
						.await;

					dev_log!(
						"grpc",
						"[AirVinegRPCService] Initiating graceful shutdown \
						 for update version {}",
						version
					);

					// Graceful shutdown implementation
					match AppState.StopAllBackgroundTasks().await {
						Err(e) => {
							dev_log!(
								"grpc",
								"error: [AirVinegRPCService] Failed to \
								 initiate graceful shutdown: {}",
								e
							);

							// Attempt rollback when graceful shutdown fails
							dev_log!(
								"grpc",
								"warn: [AirVinegRPCService] Rollback \
								 initiated due to graceful shutdown failure"
							);

							match self_clone.PerformRollback(&version).await {
								Err(rollback_error) => {
									dev_log!(
										"grpc",
										"error: [AirVinegRPCService] Rollback \
										 failed: {}",
										rollback_error
									);
								},

								Ok(_) => {
									dev_log!(
										"grpc",
										"[AirVinegRPCService] Rollback \
										 completed successfully"
									);
								},
							}
						},

						Ok(_) => {},
					}
				});

				Ok(Response::new(ApplyUpdateResponse {
					error:String::new(),
					request_id,
					success:true,
				}))
			},

			Ok(false) => {
				let error_msg =
					"Update verification failed: checksum mismatch".to_string();

				self.AppState
					.UpdateRequestStatus(
						&request_id,
						crate::ApplicationState::RequestState::Enum::Failed(
							error_msg.clone(),
						),
						None,
					)
					.await
					.ok();

				dev_log!("grpc", "error: [AirVinegRPCService] {}", error_msg);

				// Clean up rollback backup if verification failed
				let _ = self.CleanupRollbackBackup(&RequestData.version).await;

				Err(Status::failed_precondition(error_msg))
			},

			Err(crate::AirError::FileSystem(e)) => {
				self.AppState
					.UpdateRequestStatus(
						&request_id,
						crate::ApplicationState::RequestState::Enum::Failed(
							e.clone(),
						),
						None,
					)
					.await
					.ok();

				dev_log!(
					"grpc",
					"error: [AirVinegRPCService] Update verification \
					 filesystem error: {}",
					e
				);

				// Clean up rollback backup if verification failed
				let _ = self.CleanupRollbackBackup(&RequestData.version).await;

				Err(Status::internal(e))
			},

			Err(e) => {
				self.AppState
					.UpdateRequestStatus(
						&request_id,
						crate::ApplicationState::RequestState::Enum::Failed(
							e.to_string(),
						),
						None,
					)
					.await
					.ok();

				dev_log!(
					"grpc",
					"error: [AirVinegRPCService] Update verification error: {}",
					e
				);

				// Clean up rollback backup if verification failed
				let _ = self.CleanupRollbackBackup(&RequestData.version).await;

				Ok(Response::new(ApplyUpdateResponse {
					error:e.to_string(),
					request_id,
					success:false,
				}))
			},
		}
	}

	// ==================== Phase 3: Download Operations ====================

	/// Response stream type used by `download_stream`.
	type DownloadStreamStream = tokio_stream::wrappers::ReceiverStream<
		std::result::Result<air_generated::DownloadStreamResponse, Status>,
	>;

	/// Streams a download to the client, flushing buffered chunks at 8 MiB and
	/// reporting progress and errors in `DownloadStreamResponse`.
	async fn download_stream(
		&self,

		request:Request<DownloadStreamRequest>,
	) -> std::result::Result<Response<Self::DownloadStreamStream>, Status> {
		let RequestData = request.into_inner();

		let request_id = RequestData.request_id.clone();

		dev_log!(
			"grpc",
			"[AirVinegRPCService] Download stream request received [ID: {}] - \
			 URL: {}",
			request_id,
			RequestData.url
		);

		A!(self.AppState
			.RegisterRequest(
				request_id.clone(),

				"downloader_stream".to_string(),
			)
			.await
			|> Internal_Status)?;

		// Validate URL
		if RequestData.url.is_empty() {
			let error_msg = "URL cannot be empty".to_string();

			self.AppState
				.UpdateRequestStatus(
					&request_id,
					crate::ApplicationState::RequestState::Enum::Failed(
						error_msg.clone(),
					),
					None,
				)
				.await
				.ok();

			return Err(Status::invalid_argument(error_msg));
		}

		// Validate URL scheme
		if !MatchURLScheme(&RequestData.url) {
			let error_msg = format!("Invalid URL scheme: {}", RequestData.url);

			self.AppState
				.UpdateRequestStatus(
					&request_id,
					crate::ApplicationState::RequestState::Enum::Failed(
						error_msg.clone(),
					),
					None,
				)
				.await
				.ok();

			return Err(Status::invalid_argument(error_msg));
		}

		// Validate URL supports range headers for streaming
		match self.ValidateRangeSupport(&RequestData.url).await {
			Ok(true) => {
				dev_log!(
					"grpc",
					"[AirVinegRPCService] URL supports range headers"
				);
			},

			Ok(false) => {
				dev_log!(
					"grpc",
					"warn: [AirVinegRPCService] URL does not support range \
					 headers, streaming may be inefficient"
				);
			},

			Err(e) => {
				let error_msg =
					format!("Failed to validate range support: {}", e);

				self.AppState
					.UpdateRequestStatus(
						&request_id,
						crate::ApplicationState::RequestState::Enum::Failed(
							error_msg.clone(),
						),
						None,
					)
					.await
					.ok();

				return Err(Status::internal(error_msg));
			},
		}

		// Create a channel for streaming responses
		let (tx, rx) = tokio::sync::mpsc::channel(100);

		// Configure chunk size (8 MiB chunks for balance between throughput and
		// latency)
		// 8 MiB
		let chunk_size = 8 * 1024 * 1024;

		// Clone necessary data for spawn task
		let url = RequestData.url.clone();

		let headers = RequestData.headers;

		let download_request_id = request_id.clone();

		let AppState = self.AppState.clone();

		// Spawn streaming task
		tokio::spawn(async move {
			// Send an initial empty response
			if tx
				.send(Ok(DownloadStreamResponse {
					chunk:vec![].into(),
					completed:false,
					downloaded:0,
					error:String::new(),
					request_id:download_request_id.clone(),
					total_size:0,
				}))
				.await
				.is_err()
			{
				dev_log!(
					"grpc",
					"warn: [AirVinegRPCService] Client disconnected before \
					 streaming started [ID: {}]",
					download_request_id
				);

				return;
			}

			// Create HTTP client with connection pooling hints
			let dns_port = crate::HTTP::DNSPort();

			let client_builder_result =
				crate::HTTP::SecuredClientBuilder(dns_port);

			let client_builder =
				A!(Take_Ok(client_builder_result, builder, e, {
					let error =
						format!("Failed to create HTTP client builder: {}", e);

					let _ = tx
						.send(Ok(DownloadStreamResponse {
							request_id:download_request_id.clone(),
							chunk:vec![].into(),
							total_size:0,
							downloaded:0,
							completed:false,
							error:error.clone(),
						}))
						.await;

					AppState
						.UpdateRequestStatus(
							&download_request_id,
							crate::ApplicationState::RequestState::Enum::Failed(
								error,
							),
							None,
						)
						.await
						.ok();

					return;
				}));

			let client_result = client_builder
				.pool_idle_timeout(std::time::Duration::from_secs(60))
				.pool_max_idle_per_host(5)
				.timeout(std::time::Duration::from_secs(300))
				.build();

			let client:reqwest::Client =
				A!(Take_Ok(client_result, client, Error, {
					let error = Error.to_string();

					let _ = tx
						.send(Ok(DownloadStreamResponse {
							request_id:download_request_id.clone(),
							chunk:vec![].into(),
							total_size:0,
							downloaded:0,
							completed:false,
							error:error.clone(),
						}))
						.await;

					AppState
						.UpdateRequestStatus(
							&download_request_id,
							crate::ApplicationState::RequestState::Enum::Failed(
								error,
							),
							None,
						)
						.await
						.ok();

					return;
				}));

			// Start streaming download
			let mut total_size:Option<u64> = None;

			let mut total_downloaded:u64 = 0;

			match client
				.get(&url)
				.headers({
					let mut Map = reqwest::header::HeaderMap::new();

					for (key, value) in headers {
						match (
							reqwest::header::HeaderName::from_bytes(
								key.as_bytes(),
							),
							reqwest::header::HeaderValue::from_str(&value),
						) {
							(Ok(header_name), Ok(header_value)) => {
								Map.insert(header_name, header_value);
							},

							_ => {},
						}
					}

					Map
				})
				.send()
				.await
			{
				Ok(response) => {
					if !response.status().is_success() {
						let error = format!(
							"Download failed with status: {}",
							response.status()
						);

						let _ = tx
							.send(Ok(DownloadStreamResponse {
								chunk:vec![].into(),
								completed:false,
								downloaded:0,
								error:error.clone(),
								request_id:download_request_id.clone(),
								total_size:0,
							}))
							.await;

						AppState
							.UpdateRequestStatus(
								&download_request_id,

								crate::ApplicationState::RequestState::Enum::Failed(error),

								None,
							)
							.await
							.ok();

						return;
					}

					total_size = Some(response.content_length().unwrap_or(0));

					let response_tx = tx.clone();

					let response_id = download_request_id.clone();

					// Stream chunks to client
					let mut stream = response.bytes_stream();

					let mut buffer = Vec::with_capacity(chunk_size);

					let mut last_progress:f32 = 0.0;

					while let Some(chunk_result) =
						TokioStreamExt::next(&mut stream).await
					{
						if AppState
							.IsRequestCancelled(&download_request_id)
							.await
						{
							dev_log!(
								"grpc",
								"[AirVinegRPCService] Download cancelled by \
								 client [ID: {}]",
								download_request_id
							);

							AppState
								.UpdateRequestStatus(
									&download_request_id,

									crate::ApplicationState::RequestState::Enum::Cancelled,

									None,
								)
								.await
								.ok();

							return;
						}

						match chunk_result {
							Ok(chunk) => {
								buffer.extend_from_slice(&chunk);

								total_downloaded += chunk.len() as u64;

								// Send chunk when buffer reaches target size
								if buffer.len() >= chunk_size {
									// Compute the chunk checksum (discarded;
									// not sent)
									let _chunk_checksum =
										CalculateChunkChecksum(&buffer);

									// Calculate progress
									let progress = match total_size {
										Some(ts) => {
											if ts > 0 {
												(total_downloaded as f32
													/ ts as f32)
													* 100.0
											} else {
												0.0
											}
										},

										None => 0.0,
									};

									// Update request status periodically
									if progress - last_progress >= 5.0 {
										AppState
											.UpdateRequestStatus(
												&download_request_id,

												crate::ApplicationState::RequestState::Enum::InProgress,

												Some(progress),
											)
											.await
											.ok();

										last_progress = progress;
									}

									if response_tx
										.send(Ok(DownloadStreamResponse {
											chunk:buffer.clone().into(),
											completed:false,
											downloaded:total_downloaded,
											error:String::new(),
											request_id:response_id.clone(),
											total_size:total_size.unwrap_or(0),
										}))
										.await
										.is_err()
									{
										dev_log!(
											"grpc",
											"warn: [AirVinegRPCService] \
											 Client disconnected during \
											 streaming [ID: {}]",
											download_request_id
										);

										AppState
											.UpdateRequestStatus(
												&download_request_id,

												crate::ApplicationState::RequestState::Enum::Failed(
													"Client disconnected".to_string(),
												),

												None,
											)
											.await
											.ok();

										return;
									}

									dev_log!(
										"grpc",
										"[AirVinegRPCService] Sent chunk of \
										 {} bytes [ID: {}] - Progress: {:.1}%",
										buffer.len(),
										download_request_id,
										progress
									);

									buffer.clear();
								}
							},
							Err(e) => {
								let error = format!("Download error: {}", e);

								dev_log!(
									"grpc",
									"error: [AirVinegRPCService] Stream \
									 download failed [ID: {}]: {}",
									download_request_id,
									error
								);

								let _ = response_tx
									.send(Ok(DownloadStreamResponse {
										chunk:vec![].into(),
										completed:false,
										downloaded:total_downloaded,
										error:error.clone(),
										request_id:response_id.clone(),
										total_size:total_size.unwrap_or(0),
									}))
									.await;

								AppState
									.UpdateRequestStatus(
										&download_request_id,

										crate::ApplicationState::RequestState::Enum::Failed(error),

										None,
									)
									.await
									.ok();

								return;
							},
						}
					}

					// Send remaining buffered data
					if !buffer.is_empty() {
						let _chunk_checksum = CalculateChunkChecksum(&buffer);

						if tx
							.send(Ok(DownloadStreamResponse {
								chunk:buffer.into(),
								completed:false,
								downloaded:total_downloaded,
								error:String::new(),
								request_id:download_request_id.clone(),
								total_size:total_size.unwrap_or(0),
							}))
							.await
							.is_err()
						{
							dev_log!(
								"grpc",
								"warn: [AirVinegRPCService] Client \
								 disconnected while sending final chunk [ID: \
								 {}]",
								download_request_id
							);

							return;
						}
					}

					// Send completion signal
					AppState
						.UpdateRequestStatus(
							&download_request_id,

							crate::ApplicationState::RequestState::Enum::Completed,

							Some(100.0),
						)
						.await
						.ok();

					let _ = tx
						.send(Ok(DownloadStreamResponse {
							chunk:vec![].into(),
							completed:true,
							downloaded:total_downloaded,
							error:String::new(),
							request_id,
							total_size:total_size.unwrap_or(0),
						}))
						.await;

					dev_log!(
						"grpc",
						"[AirVinegRPCService] Stream download completed [ID: \
						 {}] - Total: {} bytes",
						download_request_id,
						total_downloaded
					);
				},
				Err(e) => {
					let error =
						format!("Failed to start streaming download: {}", e);

					dev_log!(
						"grpc",
						"error: [AirVinegRPCService] Stream download error \
						 [ID: {}]: {}",
						download_request_id,
						error
					);

					let _ = tx
						.send(Ok(DownloadStreamResponse {
							chunk:vec![].into(),
							completed:false,
							downloaded:0,
							error:error.clone(),
							request_id:download_request_id.clone(),
							total_size:0,
						}))
						.await;

					AppState
						.UpdateRequestStatus(
							&download_request_id,
							crate::ApplicationState::RequestState::Enum::Failed(
								error,
							),
							None,
						)
						.await
						.ok();
				},
			}
		});

		Ok(Response::new(tokio_stream::wrappers::ReceiverStream::new(rx)))
	}

	// ==================== Phase 4: Indexing Operations ====================

	/// Handle file search requests
	async fn search_files(
		&self,

		request:Request<SearchRequest>,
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
				error:"Search query cannot be empty".to_string(),
				request_id,
				results:vec![],
				total_results:0,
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
				SearchQuery {
					case_sensitive:false,
					max_results:RequestData.max_results,
					mode:SearchMode::Literal,
					page:1,
					query:RequestData.query.clone(),
					regex:None,
					whole_word:false,
				},
				path,
				None,
			)
			.await
		{
			Ok(search_results) => {
				// Convert from internal SearchResult to proto FileResult
				let mut file_results = Vec::new();

				for r in search_results {
					// Create a preview from the first match if available
					let (match_preview, line_number) = match r.matches.first() {
						Some(first_match) => {
							(
								first_match.line_content.clone(),
								first_match.line_number,
							)
						},

						None => (String::new(), 0),
					};

					// Get file size from metadata or filesystem
					let size = match self
						.FileIndexer
						.GetFileInfo(r.path.clone())
						.await
					{
						Ok(Some(metadata)) => metadata.size,

						_ => {
							match std::fs::metadata(&r.path) {
								Ok(file_metadata) => file_metadata.len(),

								_ => 0,
							}
						},
					};

					file_results.push(FileResult {
						line_number,
						match_preview,
						path:r.path,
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
					error:String::new(),
					request_id,
					results:file_results,
					total_results:result_count as u32,
				}))
			},

			Err(e) => {
				dev_log!(
					"grpc",
					"error: [AirVinegRPCService] Search failed: {}",
					e
				);

				Ok(Response::new(SearchResponse {
					error:e.to_string(),
					request_id,
					results:vec![],
					total_results:0,
				}))
			},
		}
	}

	/// Handle get file info requests
	async fn get_file_info(
		&self,

		request:Request<FileInfoRequest>,
	) -> std::result::Result<Response<FileInfoResponse>, Status> {
		let RequestData = request.into_inner();

		let request_id = RequestData.request_id.clone();

		dev_log!(
			"grpc",
			"[AirVinegRPCService] Get file info request: {}",
			RequestData.path
		);

		// Validate path
		if RequestData.path.is_empty() {
			return Ok(Response::new(FileInfoResponse {
				checksum:String::new(),
				error:"Path cannot be empty".to_string(),
				exists:false,
				mime_type:String::new(),
				modified_time:0,
				request_id,
				size:0,
			}));
		}

		// Get file metadata
		use std::path::Path;

		let path = Path::new(&RequestData.path);

		if !path.exists() {
			return Ok(Response::new(FileInfoResponse {
				checksum:String::new(),
				error:String::new(),
				exists:false,
				mime_type:String::new(),
				modified_time:0,
				request_id,
				size:0, // File not found is not an error
			}));
		}

		// Get file metadata using std::fs
		match std::fs::metadata(path) {
			Ok(metadata) => {
				let modified_time = metadata
					.modified()
					.ok()
					.and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
					.map(|d| d.as_secs())
					.unwrap_or(0);

				// Detect MIME type
				let mime_type = self.DetectMimeType(path);

				// Calculate the SHA-256 file checksum for this request
				let checksum =
					CalculateFileChecksum(path).await.unwrap_or_else(|e| {
						dev_log!(
							"grpc",
							"warn: [AirVinegRPCService] Failed to calculate \
							 checksum: {}",
							e
						);

						String::new()
					});

				Ok(Response::new(FileInfoResponse {
					checksum,
					error:String::new(),
					exists:true,
					mime_type,
					modified_time,
					request_id,
					size:metadata.len(),
				}))
			},

			Err(e) => {
				dev_log!(
					"grpc",
					"error: [AirVinegRPCService] Failed to get file metadata: \
					 {}",
					e
				);

				Ok(Response::new(FileInfoResponse {
					checksum:String::new(),
					error:e.to_string(),
					exists:false,
					mime_type:String::new(),
					modified_time:0,
					request_id,
					size:0,
				}))
			},
		}
	}

	// ==================== Phase 5: Monitoring & Metrics ====================

	/// Handle get metrics requests
	async fn get_metrics(
		&self,

		request:Request<MetricsRequest>,
	) -> std::result::Result<Response<MetricsResponse>, Status> {
		let RequestData = request.into_inner();

		let request_id = RequestData.request_id.clone();

		dev_log!(
			"grpc",
			"[AirVinegRPCService] Get metrics request: type='{}'",
			RequestData.metric_type
		);

		let metrics = self.AppState.GetMetrics().await;

		let mut metrics_map = std::collections::HashMap::new();

		// Performance metrics
		if RequestData.metric_type.is_empty()
			|| RequestData.metric_type == "performance"
		{
			metrics_map.insert(
				"uptime_seconds".to_string(),
				metrics.UptimeSeconds.to_string(),
			);

			metrics_map.insert(
				"total_requests".to_string(),
				metrics.TotalRequest.to_string(),
			);

			metrics_map.insert(
				"successful_requests".to_string(),
				metrics.SuccessfulRequest.to_string(),
			);

			metrics_map.insert(
				"failed_requests".to_string(),
				metrics.FailedRequest.to_string(),
			);

			metrics_map.insert(
				"average_response_time_ms".to_string(),
				metrics.AverageResponseTime.to_string(),
			);
		}

		// Request metrics
		if RequestData.metric_type.is_empty()
			|| RequestData.metric_type == "requests"
		{
			metrics_map.insert(
				"ActiveRequests".to_string(),
				self.AppState.GetActiveRequestCount().await.to_string(),
			);
		}

		Ok(Response::new(MetricsResponse {
			error:String::new(),
			metrics:metrics_map,
			request_id,
		}))
	}

	/// Handle get resource usage requests
	async fn get_resource_usage(
		&self,

		request:Request<ResourceUsageRequest>,
	) -> std::result::Result<Response<ResourceUsageResponse>, Status> {
		let RequestData = request.into_inner();

		let request_id = RequestData.request_id.clone();

		dev_log!("grpc", "[AirVinegRPCService] Get resource usage request");

		let resources = self.AppState.GetResourceUsage().await;

		Ok(Response::new(ResourceUsageResponse {
			cpu_usage_percent:resources.CPUUsagePercent,
			disk_usage_mb:resources.DiskUsageMb,
			error:String::new(),
			memory_usage_mb:resources.MemoryUsageMb,
			network_usage_mbps:resources.NetworkUsageMbps,
			request_id,
		}))
	}

	/// Handle set resource limits requests
	async fn set_resource_limits(
		&self,

		request:Request<ResourceLimitsRequest>,
	) -> std::result::Result<Response<ResourceLimitsResponse>, Status> {
		let RequestData = request.into_inner();

		let request_id = RequestData.request_id.clone();

		dev_log!(
			"grpc",
			"[AirVinegRPCService] Set resource limits: memory={}MB, cpu={}%, \
			 disk={}MB",
			RequestData.memory_limit_mb,
			RequestData.cpu_limit_percent,
			RequestData.disk_limit_mb
		);

		// Validate limits
		if RequestData.memory_limit_mb == 0 {
			return Ok(Response::new(ResourceLimitsResponse {
				error:"Memory limit must be greater than 0".to_string(),
				request_id,
				success:false,
			}));
		}

		if RequestData.cpu_limit_percent > 100 {
			return Ok(Response::new(ResourceLimitsResponse {
				error:"CPU limit cannot exceed 100%".to_string(),
				request_id,
				success:false,
			}));
		}

		// Apply new limits via ApplicationState
		let result = self
			.AppState
			.SetResourceLimits(
				Some(RequestData.memory_limit_mb as u64),
				Some(RequestData.cpu_limit_percent as f64),
				Some(RequestData.disk_limit_mb as u64),
			)
			.await;

		match result {
			Ok(_) => {
				Ok(Response::new(ResourceLimitsResponse {
					error:String::new(),
					request_id,
					success:true,
				}))
			},

			Err(e) => {
				Ok(Response::new(ResourceLimitsResponse {
					error:e.to_string(),
					request_id,
					success:false,
				}))
			},
		}
	}

	// ==================== Phase 6: Configuration Management
	// ====================

	/// Handle get configuration requests
	async fn get_configuration(
		&self,

		request:Request<ConfigurationRequest>,
	) -> std::result::Result<Response<ConfigurationResponse>, Status> {
		let RequestData = request.into_inner();

		let request_id = RequestData.request_id.clone();

		dev_log!(
			"grpc",
			"[AirVinegRPCService] Get configuration request: section='{}'",
			RequestData.section
		);

		// Get configuration from ApplicationState
		let config = self.AppState.GetConfiguration().await;

		let mut config_map = std::collections::HashMap::new();

		// Serialize config to map, filter by section if specified
		match RequestData.section.as_str() {
			"grpc" => {
				config_map.insert(
					"bind_address".to_string(),
					config.gRPC.BindAddress.clone(),
				);

				config_map.insert(
					"max_connections".to_string(),
					config.gRPC.MaxConnections.to_string(),
				);

				config_map.insert(
					"request_timeout_secs".to_string(),
					config.gRPC.RequestTimeoutSecs.to_string(),
				);
			},

			"authentication" => {
				config_map.insert(
					"enabled".to_string(),
					config.Authentication.Enabled.to_string(),
				);

				config_map.insert(
					"credentials_path".to_string(),
					"***REDACTED***".to_string(),
				);

				config_map.insert(
					"token_expiration_hours".to_string(),
					config.Authentication.TokenExpirationHours.to_string(),
				);

				config_map.insert(
					"max_sessions".to_string(),
					config.Authentication.MaxSessions.to_string(),
				);
			},

			"updates" => {
				config_map.insert(
					"enabled".to_string(),
					config.Updates.Enabled.to_string(),
				);

				config_map.insert(
					"check_interval_hours".to_string(),
					config.Updates.CheckIntervalHours.to_string(),
				);

				config_map.insert(
					"update_server_url".to_string(),
					config.Updates.UpdateServerURL.clone(),
				);

				config_map.insert(
					"auto_download".to_string(),
					config.Updates.AutoDownload.to_string(),
				);

				config_map.insert(
					"auto_install".to_string(),
					config.Updates.AutoInstall.to_string(),
				);

				config_map.insert(
					"channel".to_string(),
					config.Updates.Channel.clone(),
				);
			},

			"downloader" => {
				config_map.insert(
					"enabled".to_string(),
					config.Downloader.Enabled.to_string(),
				);

				config_map.insert(
					"max_concurrent_downloads".to_string(),
					config.Downloader.MaxConcurrentDownloads.to_string(),
				);

				config_map.insert(
					"download_timeout_secs".to_string(),
					config.Downloader.DownloadTimeoutSecs.to_string(),
				);

				config_map.insert(
					"max_retries".to_string(),
					config.Downloader.MaxRetries.to_string(),
				);

				config_map.insert(
					"cache_directory".to_string(),
					config.Downloader.CacheDirectory.clone(),
				);
			},

			"indexing" => {
				config_map.insert(
					"enabled".to_string(),
					config.Indexing.Enabled.to_string(),
				);

				config_map.insert(
					"max_file_size_mb".to_string(),
					config.Indexing.MaxFileSizeMb.to_string(),
				);

				config_map.insert(
					"file_types".to_string(),
					config.Indexing.FileTypes.join(","),
				);

				config_map.insert(
					"update_interval_minutes".to_string(),
					config.Indexing.UpdateIntervalMinutes.to_string(),
				);

				config_map.insert(
					"index_directory".to_string(),
					config.Indexing.IndexDirectory.clone(),
				);

				config_map.insert(
					"max_parallel_indexing".to_string(),
					config.Indexing.MaxParallelIndexing.to_string(),
				);
			},

			"logging" => {
				config_map
					.insert("level".to_string(), config.Logging.Level.clone());

				config_map.insert(
					"file_path".to_string(),
					config.Logging.FilePath.clone().unwrap_or_default(),
				);

				config_map.insert(
					"console_enabled".to_string(),
					config.Logging.ConsoleEnabled.to_string(),
				);

				config_map.insert(
					"max_file_size_mb".to_string(),
					config.Logging.MaxFileSizeMb.to_string(),
				);

				config_map.insert(
					"max_files".to_string(),
					config.Logging.MaxFiles.to_string(),
				);
			},

			"performance" => {
				config_map.insert(
					"memory_limit_mb".to_string(),
					config.Performance.MemoryLimitMb.to_string(),
				);

				config_map.insert(
					"cpu_limit_percent".to_string(),
					config.Performance.CPULimitPercent.to_string(),
				);

				config_map.insert(
					"disk_limit_mb".to_string(),
					config.Performance.DiskLimitMb.to_string(),
				);

				config_map.insert(
					"background_task_interval_secs".to_string(),
					config.Performance.BackgroundTaskIntervalSecs.to_string(),
				);
			},

			_ => {
				// Unknown or empty section: return the `_grpc_enabled` marker
				config_map
					.insert("_grpc_enabled".to_string(), "true".to_string());
			},
		}

		Ok(Response::new(ConfigurationResponse {
			configuration:config_map,
			error:String::new(),
			request_id,
		}))
	}

	/// Handle update configuration requests
	async fn update_configuration(
		&self,

		request:Request<UpdateConfigurationRequest>,
	) -> std::result::Result<Response<UpdateConfigurationResponse>, Status>
	{
		let RequestData = request.into_inner();

		let request_id = RequestData.request_id.clone();

		dev_log!(
			"grpc",
			"[AirVinegRPCService] Update configuration request: section='{}'",
			RequestData.section
		);

		// Validate section
		if ![
			"grpc",
			"authentication",
			"updates",
			"downloader",
			"indexing",
			"logging",
			"performance",
			"",
		]
		.contains(&RequestData.section.as_str())
		{
			return Ok(Response::new(UpdateConfigurationResponse {
				error:"Invalid configuration section".to_string(),
				request_id,
				success:false,
			}));
		}

		// Update configuration via ApplicationState
		let result = self
			.AppState
			.UpdateConfiguration(RequestData.section, RequestData.updates)
			.await;

		match result {
			Ok(_) => {
				Ok(Response::new(UpdateConfigurationResponse {
					error:String::new(),
					request_id,
					success:true,
				}))
			},

			Err(e) => {
				Ok(Response::new(UpdateConfigurationResponse {
					error:e.to_string(),
					request_id,
					success:false,
				}))
			},
		}
	}

	/// Handle a daemon restart request.
	///
	/// An empty `service` signals the daemon loop to shut down and relaunch the
	/// same executable with the same arguments. A named service restarts that
	/// service in place: `authentication`, `updates` and `downloader` stop and
	/// restart their background task, and `indexing` recovers the index store;
	/// an unknown service name is refused with the known names.
	async fn restart(
		&self,

		request:Request<RestartRequest>,
	) -> std::result::Result<Response<RestartResponse>, Status> {
		let RequestData = request.into_inner();

		let request_id = RequestData.request_id.clone();

		if !RequestData.service.trim().is_empty() {
			let Canonical =
				match RequestData.service.trim().to_lowercase().as_str() {
					"authentication" | "auth" => "authentication",

					"updates" | "update" => "updates",

					"downloader" | "download" | "downloads" => "downloader",

					"indexing" | "index" | "indexer" => "indexing",

					_ => {
						let message = format!(
							"Unknown service '{}'; restartable services: \
						 authentication, updates, downloader, indexing",
							RequestData.service
						);

						dev_log!(
							"lifecycle",
							"[AirVinegRPCService] Restart refused: {}",
							message
						);

						return Ok(Response::new(RestartResponse {
							error:String::new(),
							message,
							request_id,
							success:false,
						}));
					},
				};

			let _ = self
				.AppState
				.UpdateServiceStatus(Canonical, ServiceStatus::Stopping)
				.await;

			let Outcome:Result<()> = match Canonical {
				"authentication" => {
					self.AuthService.StopBackgroundTasks().await;

					self.AuthService.StartBackgroundTasks().await.map(|_| ())
				},

				"updates" => {
					self.UpdateManager.StopBackgroundTasks().await;

					self.UpdateManager.StartBackgroundTasks().await
				},

				"downloader" => {
					self.DownloadManager.StopBackgroundTasks().await;

					self.DownloadManager
						.StartBackgroundTasks()
						.await
						.map(|_| ())
				},

				_ => self.FileIndexer.RecoverFromCorruption().await,
			};

			return match Outcome {
				Ok(()) => {
					let _ = self
						.AppState
						.UpdateServiceStatus(Canonical, ServiceStatus::Running)
						.await;

					Ok(Response::new(RestartResponse {
						error:String::new(),
						message:format!("Service '{}' restarted", Canonical),
						request_id,
						success:true,
					}))
				},

				Err(Why) => {
					let Message = Why.to_string();

					let _ = self
						.AppState
						.UpdateServiceStatus(
							Canonical,
							ServiceStatus::Error(Message.clone()),
						)
						.await;

					Ok(Response::new(RestartResponse {
						error:Message.clone(),
						message:format!(
							"Service '{}' restart failed: {}",
							Canonical, Message
						),
						request_id,
						success:false,
					}))
				},
			};
		}

		dev_log!(
			"lifecycle",
			"[AirVinegRPCService] Restart requested (force={})",
			RequestData.force
		);

		self.AppState.RequestRestart();

		Ok(Response::new(RestartResponse {
			error:String::new(),
			message:"Restart requested; the daemon is shutting down and \
			         will relaunch"
				.to_string(),
			request_id,
			success:true,
		}))
	}
}

// ==================== Helper Methods ====================

impl AirVinegRPCService {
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

	/// Downloads a file with exponential backoff retry (2^retry seconds),
	/// calling `progress_callback` on success and on each retry attempt.
	///
	/// # Errors
	///
	/// Returns the last `AirError` after `MaxRetries` retries are exhausted.
	async fn DownloadFileWithRetry(
		&self,

		request_id:&str,

		url:String,

		DestinationPath:String,

		checksum:String,

		progress_callback:Option<Box<dyn Fn(f32) + Send>>,
	) -> Result<crate::Downloader::Type::DownloadResult> {
		let config = self.AppState.GetConfiguration().await.Downloader.clone();

		let mut retries = 0;

		loop {
			match self
				.DownloadManager
				.DownloadFile(
					url.clone(),
					DestinationPath.clone(),
					checksum.clone(),
				)
				.await
			{
				Ok(file_info) => {
					match progress_callback {
						Some(ref callback) => {
							callback(100.0);
						},

						None => {},
					}

					return Ok(file_info);
				},

				Err(e) => {
					if retries < config.MaxRetries as usize {
						retries += 1;

						let backoff_secs = 2u64.pow(retries as u32);

						dev_log!(
							"grpc",
							"warn: [AirVinegRPCService] Download failed [ID: \
							 {}], retrying (attempt {}/{}): {} - Backing off \
							 {} seconds",
							request_id,
							retries,
							config.MaxRetries,
							e,
							backoff_secs
						);

						match progress_callback {
							Some(ref callback) => {
								// Notify retry attempts

								callback(
									(retries as f32 / config.MaxRetries as f32)
										* 10.0,
								);
							},

							None => {},
						}

						tokio::time::sleep(tokio::time::Duration::from_secs(
							backoff_secs,
						))
						.await;
					} else {
						dev_log!(
							"grpc",
							"error: [AirVinegRPCService] Download failed \
							 after {} retries [ID: {}]: {}",
							config.MaxRetries,
							request_id,
							e
						);

						return Err(e);
					}
				},
			}
		}
	}

	/// Sends a HEAD request and returns `true` only when `accept-ranges` is
	/// `bytes`.
	///
	/// # Errors
	///
	/// Returns `AirError::Network` when the HTTP client cannot be built or the
	/// HEAD request fails.
	async fn ValidateRangeSupport(&self, url:&str) -> Result<bool> {
		let client = crate::HTTP::SecuredClientBuilder(crate::HTTP::DNSPort())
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

		let response:reqwest::Response =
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
			.map(|v:&reqwest::header::HeaderValue| v.to_str().unwrap_or("none"))
			.unwrap_or("none");

		Ok(accepts_ranges == "bytes")
	}

	/// Creates the `<cache>/rollback` directory and a
	/// `backup-<version>.marker` file recording the version, timestamp and
	/// `rollback_available=true`.
	///
	/// # Errors
	///
	/// Returns `AirError::FileSystem` when the directory or marker cannot be
	/// created.
	async fn PrepareRollbackBackup(&self, version:&str) -> Result<()> {
		let cache_dir = self.UpdateManager.GetLiveCacheDirectory().await?;

		let rollback_dir = cache_dir.join("rollback");

		// Create rollback directory if it doesn't exist
		match tokio::fs::create_dir_all(&rollback_dir).await {
			Err(e) => {
				return Err(AirError::FileSystem(format!(
					"Failed to create rollback directory: {}",
					e
				)));
			},

			Ok(_) => {},
		}

		// Create backup marker file with version
		let backup_file =
			rollback_dir.join(format!("backup-{}.marker", version));

		match tokio::fs::write(
			&backup_file,
			format!(
				"version={}\ntimestamp={}\nrollback_available=true",
				version,
				chrono::Utc::now().to_rfc3339()
			),
		)
		.await
		{
			Err(e) => {
				return Err(AirError::FileSystem(format!(
					"Failed to create backup marker: {}",
					e
				)));
			},

			Ok(_) => {},
		}

		dev_log!(
			"grpc",
			"[AirVinegRPCService] Rollback backup prepared for version {} at \
			 {:?}",
			version,
			backup_file
		);

		Ok(())
	}

	/// Removes the `backup-<version>.marker` file when it exists.
	///
	/// # Errors
	///
	/// Returns `AirError::FileSystem` when the marker exists but cannot be
	/// removed.
	async fn CleanupRollbackBackup(&self, version:&str) -> Result<()> {
		let cache_dir = self.UpdateManager.GetLiveCacheDirectory().await?;

		let rollback_dir = cache_dir.join("rollback");

		let backup_file =
			rollback_dir.join(format!("backup-{}.marker", version));

		if backup_file.exists() {
			match tokio::fs::remove_file(&backup_file).await {
				Err(e) => {
					return Err(AirError::FileSystem(format!(
						"Failed to cleanup rollback backup: {}",
						e
					)));
				},

				Ok(_) => {},
			}

			dev_log!(
				"grpc",
				"[AirVinegRPCService] Rollback backup cleaned up for version \
				 {}",
				version
			);
		}

		Ok(())
	}

	/// Checks that the rollback marker exists and is marked available, then
	/// removes it; no binaries or configuration are restored.
	///
	/// # Errors
	///
	/// Returns an error when the marker is missing, cannot be read, or does
	/// not contain `rollback_available=true`.
	async fn PerformRollback(&self, version:&str) -> Result<()> {
		let cache_dir = self.UpdateManager.GetLiveCacheDirectory().await?;

		let rollback_dir = cache_dir.join("rollback");

		let backup_file =
			rollback_dir.join(format!("backup-{}.marker", version));

		A!(Guard(
			backup_file.exists(),
			AirError::FileSystem(format!(
				"Rollback backup not found for version {}",
				version
			))
		));

		dev_log!(
			"grpc",
			"[AirVinegRPCService] Starting rollback for version {}",
			version
		);

		// Read backup marker
		let marker_content = A!(tokio::fs::read_to_string(&backup_file)
			.await
			|> Context("Failed to read backup marker"))?;

		// Parse marker content
		let mut timestamp = None;

		let mut rollback_available = false;

		for line in marker_content.lines() {
			match line.strip_prefix("timestamp=") {
				Some(value) => {
					timestamp = Some(value.to_string());
				},

				_ => {
					if line == "rollback_available=true" {
						rollback_available = true;
					}
				},
			}
		}

		A!(Guard(
			rollback_available,
			AirError::Validation(
				"Rollback not available for this version".to_string()
			)
		));

		// The marker records intent only; no binary or configuration restore is
		// performed here.

		dev_log!(
			"grpc",
			"[AirVinegRPCService] Rollback completed for version {} (backup \
			 timestamp: {:?})",
			version,
			timestamp
		);

		// Cleanup backup marker after successful rollback
		match tokio::fs::remove_file(&backup_file).await {
			Err(e) => {
				dev_log!(
					"grpc",
					"warn: [AirVinegRPCService] Failed to cleanup backup \
					 marker after rollback: {}",
					e
				);
			},

			Ok(_) => {},
		}

		Ok(())
	}
}

/// Returns `true` when `url` starts with `http://` or `https://`,
/// case-insensitively.
fn MatchURLScheme(url:&str) -> bool {
	url.to_lowercase().starts_with("http://")
		|| url.to_lowercase().starts_with("https://")
}

/// Returns the hex-encoded SHA-256 of `chunk`.
fn CalculateChunkChecksum(chunk:&[u8]) -> String {
	// sha2 0.11: see note in Indexing/Scan/ScanFile.rs - `hex::encode`
	// substitutes for the removed `LowerHex` impl on the digest output.
	use sha2::{Digest, Sha256};

	let mut hasher = Sha256::new();

	hasher.update(chunk);

	hex::encode(hasher.finalize())
}

/// Returns the hex-encoded SHA-256 of the file at `path`, read in 8192-byte
/// chunks.
///
/// # Errors
///
/// Returns `AirError::FileSystem` when the file cannot be opened or read.
async fn CalculateFileChecksum(path:&std::path::Path) -> Result<String> {
	use sha2::{Digest, Sha256};
	use tokio::io::AsyncReadExt;

	let mut file = tokio::fs::File::open(path).await.map_err(|e| {
		AirError::FileSystem(format!("Failed to open file for checksum: {}", e))
	})?;

	let mut hasher = Sha256::new();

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

		hasher.update(&buffer[..bytes_read]);
	}

	Ok(hex::encode(hasher.finalize()))
}
