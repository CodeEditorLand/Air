//! # LibraryAir::Updates::Manager::UpdateManager::Methods::New::DownloadUpdate: download an update package with resumable transfer support

impl ManagerUpdateManager {
	/// Download an update package with resumable transfer support.
	///
	/// Validates disk space, resumes from a partial temp file, tracks progress
	/// and speed, verifies checksums and optional signature, and renames the
	/// temp file into place.
	///
	/// # Errors
	///
	/// Returns `AirError::Configuration` on insufficient disk space,
	/// `AirError::FileSystem` on file errors, `AirError::Network` on transfer
	/// or checksum mismatch, and `AirError::Validation` on signature failure.
	pub async fn DownloadUpdate(&self, update_info: &UpdateInfo) -> Result<()> {
		let Clock = Hosted::Time::System_Clock::New();

		let start_time = Clock.Uptime();

		// Reuse an incomplete session for the same URL so resume keeps its id
		let session_id = self
			.ResumableSession(&update_info.download_url)
			.map(|session| session.session_id)
			.unwrap_or_else(Hosted::Identity::UUID::Mint);

		dev_log!(
			"update",
			"[UpdateManager] Starting download for version {} (session: {})",
			update_info.version,
			session_id
		);

		// Check prerequisites: disk space
		// Need space for download + staging

		self.ValidateDiskSpace(update_info.size * 2).await?;

		// Update status
		{
			let mut status = self.update_status.write().await;

			status.installation_status =
				InstallationStatus::CheckingPrerequisites;

			status.last_error = None;
		}

		// Create temp file path for download
		let CacheDirectory = self.LiveCacheDirectory().await?;

		let temp_path = CacheDirectory
			.join(format!("update-{}-temp.bin", update_info.version));

		let final_path =
			CacheDirectory.join(format!("update-{}.bin", update_info.version));

		// Check if there's an existing partial download to resume
		let (downloaded_bytes, resume_from_start) = if temp_path.exists() {
			let metadata =
				tokio::fs::metadata(&temp_path).await.map_err(|e| {
					AirError::FileSystem(format!(
						"Failed to check temp file: {}",
						e
					))
				})?;

			dev_log!(
				"update",
				"[UpdateManager] Found partial download, resuming from {} \
				 bytes",
				metadata.len()
			);

			(metadata.len(), false)
		} else {
			(0, true)
		};

		// Create or open download session
		{
			let _ = self.download_sessions.insert(
				session_id.clone(),
				DownloadSession {
					cancelled: false,
					complete: false,
					download_url: update_info.download_url.clone(),
					downloaded_bytes,
					session_id: session_id.clone(),
					temp_path: temp_path.clone(),
					total_bytes: update_info.size,
				},
			);
		}

		// Begin download
		let dns_port = crate::HTTP::DNSPort::Fn();

		let client = crate::HTTP::SecuredClientWithTimeout::Fn(
			dns_port,
			Duration::from_secs(300),
		)
		.map_err(|e| {
			AirError::Network(format!("Failed to create HTTP client: {}", e))
		})?;

		let mut request_builder = client.get(&update_info.download_url);

		// Add range header for resume
		if !resume_from_start {
			request_builder = request_builder
				.header("Range", format!("bytes={}-", downloaded_bytes));
		}

		let response: reqwest::Response =
			request_builder.send().await.map_err(|e| {
				AirError::Network(format!("Failed to start download: {}", e))
			})?;

		if !response.status().is_success() && response.status() != 206 {
			dev_log!(
				"update",
				"error: [UpdateManager] Download failed with status: {}",
				response.status()
			);

			{
				let mut status = self.update_status.write().await;

				status.installation_status =
					InstallationStatus::Failed(format!(
						"Download failed with status: {}",
						response.status()
					));

				status.last_error = Some(format!(
					"Download failed with status: {}",
					response.status()
				));
			}

			self.RecordTelemetry(
				"download",
				false,
				Clock.Uptime().saturating_sub(start_time).as_millis() as u64,
				None,
				Some("Download failed".to_string()),
			)
			.await;

			return Err(AirError::Network(format!(
				"Download failed with status: {}",
				response.status()
			)));
		}

		// A server that ignores `Range` answers with 200 and the whole body.
		// Restart from zero and let `File::create` truncate the partial temp
		// file instead of appending the full body to it.
		let resumed = !resume_from_start
			&& response.status() == reqwest::StatusCode::PARTIAL_CONTENT;

		let resume_from_start = resume_from_start || !resumed;

		let downloaded_bytes = if resumed { downloaded_bytes } else { 0 };

		let total_size = match response.content_length() {
			Some(Length) => {
				if resumed {
					Length + downloaded_bytes
				} else {
					Length
				}
			},

			None => update_info.size,
		};

		let initial_downloaded =
			if resume_from_start { 0 } else { downloaded_bytes };

		// Update status to downloading
		{
			let mut status = self.update_status.write().await;

			status.installation_status = InstallationStatus::Downloading;

			status.download_progress = Some(
				((downloaded_bytes as f32 / total_size as f32) * 100.0)
					.min(100.0),
			);
		}

		// Progress tracking
		let last_update = Arc::new(Mutex::new(Clock.Uptime()));

		let last_bytes = Arc::new(Mutex::new(downloaded_bytes));

		// Open or create file
		let mut file = if resume_from_start {
			tokio::fs::File::create(&temp_path).await.map_err(|e| {
				AirError::FileSystem(format!(
					"Failed to create update file: {}",
					e
				))
			})?
		} else {
			// Open with append for resume
			tokio::fs::OpenOptions::new()
				.append(true)
				.open(&temp_path)
				.await
				.map_err(|e| {
					AirError::FileSystem(format!(
						"Failed to open update file for resume: {}",
						e
					))
				})?
		};

		let mut byte_stream = response.bytes_stream();

		let mut downloaded = initial_downloaded;

		while let Some(chunk_result) = byte_stream.next().await {
			match chunk_result {
				Ok(chunk) => {
					file.write_all({
						let Eliminated: &[u8] = &chunk;

						Eliminated
					})
					.await
					.map_err(|e| {
						AirError::FileSystem(format!(
							"Failed to write update file: {}",
							e
						))
					})?;

					downloaded += chunk.len() as u64;

					// Update progress every second
					{
						let mut last_update_guard = last_update.lock().await;

						let mut last_bytes_guard = last_bytes.lock().await;

						if Clock.Uptime().saturating_sub(*last_update_guard)
							>= Duration::from_secs(1)
						{
							let download_speed =
								(downloaded - *last_bytes_guard) as f64;

							let progress = ((downloaded as f32
								/ total_size as f32)
								* 100.0)
								.min(100.0);

							let eta_seconds = if download_speed > 0.0 {
								Some(
									(total_size - downloaded) as u64
										/ (download_speed as u64).max(1),
								)
							} else {
								None
							};

							{
								let mut status =
									self.update_status.write().await;

								status.download_progress = Some(progress);

								status.download_speed = Some(download_speed);

								status.eta_seconds = eta_seconds;
							}

							dev_log!(
								"update",
								"[UpdateManager] Download progress: {:.1}% \
								 ({}/s, ETA: {:?})",
								progress,
								self.FormatSize(download_speed),
								eta_seconds
							);

							*last_update_guard = Clock.Uptime();
							*last_bytes_guard = downloaded;
						}
					}

					// Update session
					{
						self.download_sessions.update(
							&session_id,
							|_, session| {
								session.downloaded_bytes = downloaded;
							},
						);
					}
				},

				Err(e) => {
					dev_log!(
						"update",
						"error: [UpdateManager] Download error: {}",
						e
					);

					{
						let mut status = self.update_status.write().await;

						status.installation_status = InstallationStatus::Failed(
							format!("Network error: {}", e),
						);

						status.last_error =
							Some(format!("Network error: {}", e));
					}

					self.RecordTelemetry(
						"download",
						false,
						Clock.Uptime().saturating_sub(start_time).as_millis()
							as u64,
						None,
						Some(e.to_string()),
					)
					.await;

					return Err(AirError::Network(format!(
						"Download error: {}",
						e
					)));
				},
			}
		}

		// Download complete
		{
			let mut status = self.update_status.write().await;

			status.installation_status = InstallationStatus::Downloading;

			status.download_progress = Some(100.0);
		}

		dev_log!(
			"update",
			"[UpdateManager] Download completed: {} bytes in {:.2}s",
			downloaded,
			Clock.Uptime().saturating_sub(start_time).as_secs_f64()
		);

		// Verify download integrity with all checksums
		{
			let mut status = self.update_status.write().await;

			status.installation_status = InstallationStatus::VerifyingChecksums;
		}

		self.VerifyChecksum(&temp_path, &update_info.checksum).await?;

		// Verify additional checksums if provided
		for (algorithm, expected_checksum) in &update_info.checksums {
			self.VerifyChecksumWithAlgorithm(
				&temp_path,
				algorithm,
				expected_checksum,
			)
			.await?;
		}

		// Verify cryptographic signature if provided
		match update_info.signature {
			Some(ref signature) => {
				{
					let mut status = self.update_status.write().await;

					status.installation_status =
						InstallationStatus::VerifyingSignature;
				}

				self.VerifySignature(&temp_path, signature).await?;
			},

			None => {},
		}

		// Move temp file to final location (atomic)
		if temp_path.exists() {
			tokio::fs::rename(&temp_path, &final_path).await.map_err(|e| {
				AirError::FileSystem(format!(
					"Failed to finalize download: {}",
					e
				))
			})?;
		}

		// Keep the manifest signature beside the finalized package so
		// `PlatformSignature::Verify` can verify the detached `.sig` on Linux
		// (and as defense in depth on every host). A manifest without a
		// signature removes a stale sidecar left by an earlier download.
		let mut Signature_Path = final_path.clone().into_os_string();

		Signature_Path.push(".sig");

		let Signature_Path = PathBuf::from(Signature_Path);

		match update_info.signature.as_ref() {
			Some(signature) => {
				tokio::fs::write(&Signature_Path, signature.trim())
					.await
					.map_err(|e| {
						AirError::FileSystem(format!(
							"Failed to write update signature sidecar: {}",
							e
						))
					})?;
			},

			None => {
				let _ = tokio::fs::remove_file(&Signature_Path).await;
			},
		}

		// Update session
		{
			self.download_sessions.update(&session_id, |_, session| {
				session.complete = true;
			});
		}

		// Update status to completed
		{
			let mut status = self.update_status.write().await;

			status.installation_status = InstallationStatus::Completed;

			status.download_progress = Some(100.0);
		}

		dev_log!(
			"update",
			"[UpdateManager] Update {} downloaded and verified successfully",
			update_info.version
		);

		// Record telemetry
		self.RecordTelemetry(
			"download",
			true,
			Clock.Uptime().saturating_sub(start_time).as_millis() as u64,
			Some(downloaded),
			None,
		)
		.await;

		use tokio::io::AsyncWriteExt;
		use futures_util::StreamExt;

		Ok(())
	}
}

use std::{
	path::{Path, PathBuf},
	sync::Arc,
	time::Duration,
};

use serde::{Deserialize, Serialize};
use tokio::{
	sync::{Mutex, RwLock},
	time::sleep,
};
use md5;

use crate::{
	AirError,
	Configuration::ConfigurationManager,
	Result,
	Updates::{
		Contract::{
			PackageFormat::PackageFormat,
			PlatformConfiguration::PlatformConfiguration,
			PlatformMetadata::ContractPlatformMetadata as PlatformMetadata,
			UpdateChannel::ContractUpdateChannel as UpdateChannel,
			UpdateInfo::ContractUpdateInfoRow as UpdateInfo,
			UpdateStatus::ContractUpdateStatus as UpdateStatus,
			UpdateTelemetry::ContractUpdateTelemetry as UpdateTelemetry,
		},
		Lifecycle::{
			DownloadSession::DownloadSession,
			InstallationStatus::LifecycleInstallationStatus as InstallationStatus,
			RollbackHistory::LifecycleRollbackHistory as RollbackHistory,
			RollbackState::LifecycleRollbackState as RollbackState,
		},
		Manager::UpdateManager::ManagerUpdateManager,
	},
	dev_log,
};
