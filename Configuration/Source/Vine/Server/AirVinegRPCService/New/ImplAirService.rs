#[async_trait]
impl AirService for ServerAirVinegRPCService {
	/// Handle authentication requests from Mountain
	async fn authenticate(
		&self,

		Request: Request<AuthenticationRequest>,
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

					crate::ApplicationState::RequestState::ApplicationStateRequestState::Failed(
						ErrorMessage.clone(),
					),

					None,
				)
				.await
				.ok();

			return Ok(Response::new(air_generated::AuthenticationResponse {
				error: ErrorMessage,
				request_id,
				success: false,
				token: String::new(),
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

						crate::ApplicationState::RequestState::ApplicationStateRequestState::Completed,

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
					error: String::new(),
					request_id,
					success: true,
					token,
				}))
			},

			Err(e) => {
				self.AppState
					.UpdateRequestStatus(
						&request_id,

						crate::ApplicationState::RequestState::ApplicationStateRequestState::Failed(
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
					error: e.to_string(),
					request_id,
					success: false,
					token: String::new(),
				}))
			},
		}
	}

	/// Handle update check requests from Mountain
	async fn check_for_updates(
		&self,

		request: Request<UpdateCheckRequest>,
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

					crate::ApplicationState::RequestState::ApplicationStateRequestState::Failed(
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

					crate::ApplicationState::RequestState::ApplicationStateRequestState::Failed(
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

						crate::ApplicationState::RequestState::ApplicationStateRequestState::Completed,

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
					checksum: A!(UpdateInfo
						.as_ref()
						.map(|info| info.checksum.clone())
						|> Default),
					download_url: A!(UpdateInfo
						.as_ref()
						.map(|info| info.download_url.clone())
						|> Default),
					error: String::new(),
					release_notes: A!(UpdateInfo
						.as_ref()
						.map(|info| info.release_notes.clone())
						|> Default),
					request_id,
					signature: A!(UpdateInfo
						.as_ref()
						.and_then(|info| info.signature.clone())
						|> Default),
					update_available: UpdateInfo.is_some(),
					version: A!(UpdateInfo
						.as_ref()
						.map(|info| info.version.clone())
						|> Default),
				}))
			},

			Err(crate::AirError::Network(e)) => {
				self.AppState
					.UpdateRequestStatus(
						&request_id,

						crate::ApplicationState::RequestState::ApplicationStateRequestState::Failed(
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

						crate::ApplicationState::RequestState::ApplicationStateRequestState::Failed(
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
					checksum: String::new(),
					download_url: String::new(),
					error: e.to_string(),
					release_notes: String::new(),
					request_id,
					signature: String::new(),
					update_available: false,
					version: String::new(),
				}))
			},
		}
	}

	/// Handle download requests from Mountain
	async fn download_file(
		&self,

		request: Request<DownloadRequest>,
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

					crate::ApplicationState::RequestState::ApplicationStateRequestState::Failed(
						error_msg.clone(),
					),

					None,
				)
				.await
				.ok();

			return Ok(Response::new(DownloadResponse {
				checksum: String::new(),
				error: error_msg,
				file_path: String::new(),
				file_size: 0,
				request_id: download_request_id,
				success: false,
			}));
		}

		// Validate URL format
		if !MatchURLScheme(&RequestData.url) {
			let error_msg = format!("Invalid URL scheme: {}", RequestData.url);

			self.AppState
				.UpdateRequestStatus(
					&download_request_id,

					crate::ApplicationState::RequestState::ApplicationStateRequestState::Failed(
						error_msg.clone(),
					),

					None,
				)
				.await
				.ok();

			return Ok(Response::new(DownloadResponse {
				checksum: String::new(),
				error: error_msg,
				file_path: String::new(),
				file_size: 0,
				request_id: download_request_id,
				success: false,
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

									crate::ApplicationState::RequestState::ApplicationStateRequestState::Failed(error_msg.clone()),

									None,
								)
								.await
								.ok();

							return Ok(Response::new(DownloadResponse {
								checksum: String::new(),
								error: error_msg,
								file_path: String::new(),
								file_size: 0,
								request_id: download_request_id,
								success: false,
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

					Hosted::Execution::Spawn::Owned(Hosted::Execution::Lane::ExecutionLane::Background, async move {
						let _ = state
					.UpdateRequestStatus(
						&id,

						crate::ApplicationState::RequestState::ApplicationStateRequestState::InProgress,

						Some(progress),
					)
					.await;
					}).expect("Hosted::Execution spawn requires a Tokio runtime");
				})),
			)
			.await;

		match result {
			Ok(file_info) => {
				self.AppState
					.UpdateRequestStatus(
						&download_request_id,

						crate::ApplicationState::RequestState::ApplicationStateRequestState::Completed,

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
					checksum: file_info.checksum,
					error: String::new(),
					file_path: file_info.path,
					file_size: file_info.size,
					request_id: download_request_id,
					success: true,
				}))
			},

			Err(e) => {
				self.AppState
					.UpdateRequestStatus(
						&download_request_id,

						crate::ApplicationState::RequestState::ApplicationStateRequestState::Failed(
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
					checksum: String::new(),
					error: e.to_string(),
					file_path: String::new(),
					file_size: 0,
					request_id: download_request_id,
					success: false,
				}))
			},
		}
	}

	/// Handle file indexing requests from Mountain
	async fn index_files(
		&self,

		request: Request<IndexRequest>,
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
			.IndexDirectory(
				RequestData.path,
				RequestData.patterns,
				RequestData.exclude_patterns,
				RequestData.max_depth,
			)
			.await;

		match result {
			Ok(index_info) => {
				self.AppState
					.UpdateRequestStatus(
						&request_id,

						crate::ApplicationState::RequestState::ApplicationStateRequestState::Completed,

						Some(100.0),
					)
					.await
					.ok();

				Ok(Response::new(air_generated::IndexResponse {
					error: String::new(),
					files_indexed: index_info.Body.files_indexed,
					request_id,
					success: true,
					total_size: index_info.Body.total_size,
				}))
			},

			Err(e) => {
				self.AppState
					.UpdateRequestStatus(
						&request_id,

						crate::ApplicationState::RequestState::ApplicationStateRequestState::Failed(
							e.to_string(),
						),

						None,
					)
					.await
					.ok();

				Ok(Response::new(air_generated::IndexResponse {
					error: e.to_string(),
					files_indexed: 0,
					request_id,
					success: false,
					total_size: 0,
				}))
			},
		}
	}

	/// Handle status check requests from Mountain
	async fn get_status(
		&self,

		request: Request<StatusRequest>,
	) -> std::result::Result<Response<StatusResponse>, Status> {
		let _RequestData = request.into_inner();

		dev_log!("grpc", "[AirVinegRPCService] Status request received");

		let metrics = self.AppState.GetMetrics().await;

		let resources = self.AppState.GetResourceUsage().await;

		Ok(Response::new(air_generated::StatusResponse {
			active_requests: self.AppState.GetActiveRequestCount().await as u32,
			average_response_time: metrics.AverageResponseTime,
			cpu_usage_percent: resources.CPUUsagePercent,
			failed_requests: metrics.FailedRequest,
			memory_usage_mb: resources.MemoryUsageMb,
			successful_requests: metrics.SuccessfulRequest,
			total_requests: metrics.TotalRequest,
			uptime_seconds: metrics.UptimeSeconds,
			version: crate::Version.to_string(),
		}))
	}

	/// Handle service health check: healthy unless a recorded service is
	/// stopping, stopped or in error.
	async fn health_check(
		&self,

		_request: Request<HealthCheckRequest>,
	) -> std::result::Result<Response<HealthCheckResponse>, Status> {
		let ServiceStatuses = self.AppState.GetAllServiceStatuses().await;

		let healthy = ServiceStatuses.values().all(|Status| {
			!matches!(
				Status,
				ServiceStatus::Stopping
					| ServiceStatus::Stopped
					| ServiceStatus::Error(_)
			)
		});

		dev_log!(
			"grpc",
			"[AirVinegRPCService] Health check request received (healthy: {})",
			healthy
		);

		Ok(Response::new(air_generated::HealthCheckResponse {
			healthy,
			timestamp: CurrentTimestamp(),
		}))
	}

	// ==================== Phase 2: Update Operations ====================

	/// Handle download update requests
	async fn download_update(
		&self,

		request: Request<DownloadRequest>,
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

					crate::ApplicationState::RequestState::ApplicationStateRequestState::Failed(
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

					crate::ApplicationState::RequestState::ApplicationStateRequestState::Failed(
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
			self.UpdateManager
				.GetLiveCacheDirectory()
				.await
				.map_err(|e| Status::internal(e.to_string()))?
				.join("update-latest.bin")
				.to_string_lossy()
				.to_string()
		} else {
			// Use provided destination
			let dest_path = std::path::Path::new(&RequestData.destination_path);

			match dest_path.parent() {
				Some(parent) => {
					if parent.as_os_str().is_empty() {
						// Bare filename: resolve under the cache directory
						self.UpdateManager
							.GetLiveCacheDirectory()
							.await
							.map_err(|e| Status::internal(e.to_string()))?
							.join(&RequestData.destination_path)
							.to_string_lossy()
							.to_string()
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

								crate::ApplicationState::RequestState::ApplicationStateRequestState::Failed(error_msg.to_string()),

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

						crate::ApplicationState::RequestState::ApplicationStateRequestState::Completed,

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
					checksum: result.checksum,
					error: String::new(),
					file_path: result.path,
					file_size: result.size,
					request_id,
					success: true,
				}))
			},

			Err(crate::AirError::Network(e)) => {
				self.AppState
					.UpdateRequestStatus(
						&request_id,

						crate::ApplicationState::RequestState::ApplicationStateRequestState::Failed(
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

						crate::ApplicationState::RequestState::ApplicationStateRequestState::Failed(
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

						crate::ApplicationState::RequestState::ApplicationStateRequestState::Failed(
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
					checksum: String::new(),
					error: e.to_string(),
					file_path: String::new(),
					file_size: 0,
					request_id,
					success: false,
				}))
			},
		}
	}

	/// Handle apply update requests: verify the staged file, prepare a rollback
	/// marker and trigger graceful shutdown after returning the response.
	async fn apply_update(
		&self,

		request: Request<ApplyUpdateRequest>,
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

					crate::ApplicationState::RequestState::ApplicationStateRequestState::Failed(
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

					crate::ApplicationState::RequestState::ApplicationStateRequestState::Failed(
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

					crate::ApplicationState::RequestState::ApplicationStateRequestState::Failed(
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

					crate::ApplicationState::RequestState::ApplicationStateRequestState::Failed(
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

					crate::ApplicationState::RequestState::ApplicationStateRequestState::Failed(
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

						crate::ApplicationState::RequestState::ApplicationStateRequestState::Completed,

						Some(100.0),
					)
					.await
					.ok();

				// Trigger graceful shutdown after returning response
				let AppState = self.AppState.clone();

				let version = RequestData.version.clone();

				let self_clone = self.clone();

				Hosted::Execution::Spawn::Owned(
					Hosted::Execution::Lane::ExecutionLane::Background,
					async move {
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

								match self_clone.PerformRollback(&version).await
								{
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
					},
				)
				.expect("Hosted::Execution spawn requires a Tokio runtime");

				Ok(Response::new(ApplyUpdateResponse {
					error: String::new(),
					request_id,
					success: true,
				}))
			},

			Ok(false) => {
				let error_msg =
					"Update verification failed: checksum mismatch".to_string();

				self.AppState
					.UpdateRequestStatus(
						&request_id,

						crate::ApplicationState::RequestState::ApplicationStateRequestState::Failed(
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

						crate::ApplicationState::RequestState::ApplicationStateRequestState::Failed(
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

						crate::ApplicationState::RequestState::ApplicationStateRequestState::Failed(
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
					error: e.to_string(),
					request_id,
					success: false,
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

		request: Request<DownloadStreamRequest>,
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

					crate::ApplicationState::RequestState::ApplicationStateRequestState::Failed(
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

					crate::ApplicationState::RequestState::ApplicationStateRequestState::Failed(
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

						crate::ApplicationState::RequestState::ApplicationStateRequestState::Failed(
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
		Hosted::Execution::Spawn::Owned(Hosted::Execution::Lane::ExecutionLane::Background, async move {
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
			let dns_port = crate::HTTP::DNSPort::Fn();

			let client_builder_result =
				crate::HTTP::SecuredClientBuilder::Fn(dns_port);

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

							crate::ApplicationState::RequestState::ApplicationStateRequestState::Failed(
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

							crate::ApplicationState::RequestState::ApplicationStateRequestState::Failed(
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

								crate::ApplicationState::RequestState::ApplicationStateRequestState::Failed(error),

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

									crate::ApplicationState::RequestState::ApplicationStateRequestState::Cancelled,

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

												crate::ApplicationState::RequestState::ApplicationStateRequestState::InProgress,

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

												crate::ApplicationState::RequestState::ApplicationStateRequestState::Failed(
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

										crate::ApplicationState::RequestState::ApplicationStateRequestState::Failed(error),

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

							crate::ApplicationState::RequestState::ApplicationStateRequestState::Completed,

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

							crate::ApplicationState::RequestState::ApplicationStateRequestState::Failed(
								error,
							),

							None,
						)
						.await
						.ok();
				},
			}
		}).expect("Hosted::Execution spawn requires a Tokio runtime");

		Ok(Response::new(tokio_stream::wrappers::ReceiverStream::new(rx)))
	}

	// ==================== Phase 4: Indexing Operations ====================

	/// Handle file search requests
	async fn search_files(
		&self,

		request: Request<SearchRequest>,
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
				error: "Search query cannot be empty".to_string(),
				request_id,
				results: vec![],
				total_results: 0,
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
				SearchQueryBody {
					case_sensitive: false,
					max_results: RequestData.max_results,
					mode: SearchMode::Literal,
					page: 1,
					query: RequestData.query.clone(),
					regex: None,
					whole_word: false,
				}
				.Into_Row(),
				path,
				None,
			)
			.await
		{
			Ok(search_results) => {
				// Convert from internal SearchResult to proto FileResult
				let mut file_results = Vec::new();

				for r in search_results.Body.results {
					// Create a preview from the first match if available
					let (match_preview, line_number) =
						match r.Body.matches.first() {
							Some(first_match) => {
								(
									first_match.Body.line_content.clone(),
									first_match.Body.line_number,
								)
							},

							None => (String::new(), 0),
						};

					// Get file size from metadata or filesystem
					let size = match self
						.FileIndexer
						.GetFileInfo(r.Body.path.clone())
						.await
					{
						Ok(Some(metadata)) => metadata.Body.size,

						_ => {
							match std::fs::metadata(&r.Body.path) {
								Ok(file_metadata) => file_metadata.len(),

								_ => 0,
							}
						},
					};

					file_results.push(FileResult {
						line_number,
						match_preview,
						path: r.Body.path,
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
					error: String::new(),
					request_id,
					results: file_results,
					total_results: result_count as u32,
				}))
			},

			Err(e) => {
				dev_log!(
					"grpc",
					"error: [AirVinegRPCService] Search failed: {}",
					e
				);

				Ok(Response::new(SearchResponse {
					error: e.to_string(),
					request_id,
					results: vec![],
					total_results: 0,
				}))
			},
		}
	}

	/// Handle get file info requests
	async fn get_file_info(
		&self,

		request: Request<FileInfoRequest>,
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
				checksum: String::new(),
				error: "Path cannot be empty".to_string(),
				exists: false,
				mime_type: String::new(),
				modified_time: 0,
				request_id,
				size: 0,
			}));
		}

		let path = Path::new(&RequestData.path);

		if !path.exists() {
			return Ok(Response::new(FileInfoResponse {
				checksum: String::new(),
				error: String::new(),
				exists: false,
				mime_type: String::new(),
				modified_time: 0,
				request_id,
				size: 0, // File not found is not an error
			}));
		}

		// Get file metadata
		use std::path::Path;

		// Get file metadata using std::fs
		match std::fs::metadata(path) {
			Ok(metadata) => {
				let modified_time = metadata
					.modified()
					.ok()
					.map(|Time| Hosted::Time::Unix_Millis::Fn(Time) / 1000)
					.unwrap_or(0);

				// Detect MIME type
				let mime_type = self.DetectMIMEType(path);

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
					error: String::new(),
					exists: true,
					mime_type,
					modified_time,
					request_id,
					size: metadata.len(),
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
					checksum: String::new(),
					error: e.to_string(),
					exists: false,
					mime_type: String::new(),
					modified_time: 0,
					request_id,
					size: 0,
				}))
			},
		}
	}

	// ==================== Phase 5: Monitoring & Metrics ====================

	/// Handle get metrics requests
	async fn get_metrics(
		&self,

		request: Request<MetricsRequest>,
	) -> std::result::Result<Response<MetricsResponse>, Status> {
		let RequestData = request.into_inner();

		let request_id = RequestData.request_id.clone();

		dev_log!(
			"grpc",
			"[AirVinegRPCService] Get metrics request: type='{}'",
			RequestData.metric_type
		);

		let metrics = self.AppState.GetMetrics().await;

		let mut metrics_map = BBTreeMap::new();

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
			error: String::new(),
			metrics: metrics_map.into_iter().collect(),
			request_id,
		}))
	}

	/// Handle get resource usage requests
	async fn get_resource_usage(
		&self,

		request: Request<ResourceUsageRequest>,
	) -> std::result::Result<Response<ResourceUsageResponse>, Status> {
		let RequestData = request.into_inner();

		let request_id = RequestData.request_id.clone();

		dev_log!("grpc", "[AirVinegRPCService] Get resource usage request");

		let resources = self.AppState.GetResourceUsage().await;

		Ok(Response::new(ResourceUsageResponse {
			cpu_usage_percent: resources.CPUUsagePercent,
			disk_usage_mb: resources.DiskUsageMb,
			error: String::new(),
			memory_usage_mb: resources.MemoryUsageMb,
			network_usage_mbps: resources.NetworkUsageMbps,
			request_id,
		}))
	}

	/// Handle set resource limits requests
	async fn set_resource_limits(
		&self,

		request: Request<ResourceLimitsRequest>,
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
				error: "Memory limit must be greater than 0".to_string(),
				request_id,
				success: false,
			}));
		}

		if RequestData.cpu_limit_percent > 100 {
			return Ok(Response::new(ResourceLimitsResponse {
				error: "CPU limit cannot exceed 100%".to_string(),
				request_id,
				success: false,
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
					error: String::new(),
					request_id,
					success: true,
				}))
			},

			Err(e) => {
				Ok(Response::new(ResourceLimitsResponse {
					error: e.to_string(),
					request_id,
					success: false,
				}))
			},
		}
	}

	// ==================== Phase 6: Configuration Management
	// ====================

	/// Handle get configuration requests
	async fn get_configuration(
		&self,

		request: Request<ConfigurationRequest>,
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

		let mut config_map = BBTreeMap::new();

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
			configuration: config_map.into_iter().collect(),
			error: String::new(),
			request_id,
		}))
	}

	/// Handle update configuration requests
	async fn update_configuration(
		&self,

		request: Request<UpdateConfigurationRequest>,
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
				error: "Invalid configuration section".to_string(),
				request_id,
				success: false,
			}));
		}

		// Update configuration via ApplicationState
		let result = self
			.AppState
			.UpdateConfiguration(
				RequestData.section,
				RequestData.updates.into_iter().collect(),
			)
			.await;

		match result {
			Ok(_) => {
				Ok(Response::new(UpdateConfigurationResponse {
					error: String::new(),
					request_id,
					success: true,
				}))
			},

			Err(e) => {
				Ok(Response::new(UpdateConfigurationResponse {
					error: e.to_string(),
					request_id,
					success: false,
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

		request: Request<RestartRequest>,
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
							error: String::new(),
							message,
							request_id,
							success: false,
						}));
					},
				};

			let _ = self
				.AppState
				.UpdateServiceStatus(Canonical, ServiceStatus::Stopping)
				.await;

			let Outcome: Result<()> = match Canonical {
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
						error: String::new(),
						message: format!("Service '{}' restarted", Canonical),
						request_id,
						success: true,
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
						error: Message.clone(),
						message: format!(
							"Service '{}' restart failed: {}",
							Canonical, Message
						),
						request_id,
						success: false,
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
			error: String::new(),
			message: "Restart requested; the daemon is shutting down and \
			         will relaunch"
				.to_string(),
			request_id,
			success: true,
		}))
	}
}

use std::sync::Arc;

use tonic::{Request, Response, Status};
use tokio_stream::StreamExt as TokioStreamExt;
use async_trait::async_trait;
use bbtree::unsync::BBTreeMap;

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
		Server::{
			AirVinegRPCService::ServerAirVinegRPCService,
			CalculateChunkChecksum::Fn as CalculateChunkChecksum,
			CalculateFileChecksum::Fn as CalculateFileChecksum,
			MatchURLScheme::Fn as MatchURLScheme,
		},
	},
	dev_log,
};
