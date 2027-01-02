//! # LibraryAir::Vine::Server::AirVinegRPCService::New::ImplAirService::Download::DownloadStream: Stream a download to the client, flushing buffered chunks at 8 MiB and reporting progress and errors

impl ServerAirVinegRPCService {
	pub(in crate::Vine::Server::AirVinegRPCService::New::ImplAirService) async fn DownloadStream(
		&self,

		request: Request<DownloadStreamRequest>,
	) -> std::result::Result<
		Response<
			tokio_stream::wrappers::ReceiverStream<
				std::result::Result<
					air_generated::DownloadStreamResponse,
					Status,
				>,
			>,
		>,
		Status,
	> {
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
