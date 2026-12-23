//! # LibraryAir::Downloader::DownloadManager: download queue authority
//!
//! ## Contract
//!
//! - `Struct::new(<AppState>) -> Result<Self>`: manager using the downloader
//!   section of `<AppState>` for the cache directory and timeout; creates the
//!   cache directory, a secured HTTP client, a 100 MB/s token bucket and a
//!   5-permit concurrency limiter, and marks the `downloader` service
//!   `Running`.
//! - `DownloadFileWithConfig(&self, <Config>) -> Result<DownloadResult>`:
//!   validates the URL and destination, registers the download, checks disk
//!   space when enabled, downloads with retry and circuit breaking, verifies
//!   the checksum when configured, and marks the download `Completed` or
//!   `Failed`.
//! - `DownloadFile(&self, <Url>, <Destination>, <Checksum>)`: the same path
//!   with `MaxRetries` and `TimeoutSecs` taken from the live `Downloader`
//!   section.
//! - `VerifyChecksum(&self, <File>, <Expected>) -> Result<()>` and
//!   `CalculateChecksum(&self, <File>) -> Result<String>`: SHA-256 comparison
//!   (case-insensitive, optional `sha256:` prefix) and computation.
//! - `QueueDownload(&self, <Url>, <Destination>, <Checksum>, <Priority>) ->
//!   Result<String>`: appends an entry and sorts the queue by descending
//!   priority then `AddedAt`; `ProcessQueue(&self) -> Result<Option<String>>`
//!   pops one entry and spawns its download.
//! - `CancelDownload`/`PauseDownload`/`ResumeDownload`: set the download's
//!   state; a cancelled transfer removes its `.tmp` file.
//! - `DownloadFileWithChunks(&self, <Url>, <Destination>, <Checksum>,
//!   <ChunkSizeMb>) -> Result<DownloadResult>`: for files of at least 50 MiB,
//!   fetches ranges in parallel and reassembles them; smaller files go through
//!   `DownloadFile`; a zero chunk size is refused with `AirError::Validation`.
//! - `MUST NOT` report a failed or unverified download as `Completed`
//!   (mechanism: `UpdateDownloadStatus(Failed)` on the error branch).
//! - `MUST` re-read the live `Downloader` section for the cache directory,
//!   HTTP client timeout, `Enabled` gate and per-download retry/timeout
//!   settings; a disabled live section refuses new downloads with
//!   `AirError::Configuration`; the cache
//!   directory is expanded and created when missing, and the HTTP client is
//!   rebuilt when `DownloadTimeoutSecs` changed.
//! - Refuses a URL whose scheme is not `http`/`https` or that has no host
//!   (mechanism: `Result` from `ValidateAndSanitizeURL`).
//!
//! ## Limits
//!
//! - `ValidateDiskSpace` canonicalises the destination path, so with
//!   `ValidateDiskSpace` enabled a destination that does not exist yet fails
//!   with `FileSystem`.
//! - Each `DownloadWithRetry` call builds a fresh circuit breaker, so it cannot
//!   trip across downloads.
//! - `ProcessQueue` spawns `DownloadFileWithConfig`, which generates its own
//!   download id, so the queued id is not the one used for status updates.
//! - `StartBackgroundTasks` stores the loop's `AbortHandle`;
//!   `StopBackgroundTasks` aborts the loop, cancels `Downloading` entries and
//!   marks the `downloader` service `Stopped`.
//! - No progress callbacks are invoked; progress is stored on `DownloadStatus`.
//! - `SetMaxConcurrentDownloads` clamps to `[1, 20]` and `SetBandwidthLimit`
//!   clamps to `[1, 1000]` MB/s.
//! - The `ConcurrentLimiter` permit count is still fixed at startup (5) and is
//!   changed only by `SetMaxConcurrentDownloads`, not by live configuration.
//! - Localhost and private-range hosts are rejected only in release builds;
//!   debug builds allow them.
//! - Implementation detail: `ExpectedChecksumFromConfig` is a private helper
//!   used only by `DownloadWithRetry`; `ParallelDownloadResult` is unused.
//! - `Default for DownloadStatistics` is implemented in this file rather than
//!   beside `DownloadStatistics` in `Downloader::Type`.

use std::{
	collections::VecDeque,
	path::{Path, PathBuf},
	sync::{
		Arc,
		atomic::{AtomicU64, Ordering},
	},
	time::{Duration, Instant},
};

use bbtree::BBTreeMap;
use serde::{Deserialize, Serialize};
use tokio::sync::{RwLock, Semaphore};

use crate::{
	AirError,
	ApplicationState::ApplicationState::Struct as AppState,
	Configuration::ConfigurationManager,
	Result,
	Utility,
	dev_log,
};
use super::{
	RateLimit::TokenBucket,
	Type::{
		DownloadConfig,
		DownloadPriority,
		DownloadResult,
		DownloadState,
		DownloadStatistics,
		DownloadStatus,
		ProgressCallback,
		QueuedDownload,
	},
};

/// Download manager: queue, transfers, retries, verification and statistics.
pub struct Struct {
	/// Application state reference
	AppState:Arc<AppState>,

	/// Active downloads tracking
	ActiveDownloads:Arc<BBTreeMap<String, DownloadStatus>>,

	/// Download queue with priority ordering
	DownloadQueue:Arc<RwLock<VecDeque<QueuedDownload>>>,

	/// Download cache directory
	CacheDirectory:PathBuf,

	/// HTTP client with connection pooling, rebuilt when the configured
	/// `Downloader.DownloadTimeoutSecs` changes.
	client:Arc<RwLock<reqwest::Client>>,

	/// Timeout in seconds used to build `client`.
	ClientTimeoutSecs:Arc<AtomicU64>,

	/// Checksum verifier helper
	ChecksumVerifier:Arc<crate::Security::ChecksumVerifier::Struct>,

	/// Bandwidth limiter for global control
	BandwidthLimiter:Arc<Semaphore>,

	/// Token bucket for rate limiting
	TokenBucket:Arc<RwLock<TokenBucket>>,

	/// Concurrent download limiter
	ConcurrentLimiter:Arc<Semaphore>,

	/// Download statistics
	statistics:Arc<RwLock<DownloadStatistics>>,

	/// Abort handle of the loop spawned by `StartBackgroundTasks`
	BackgroundTask:Arc<RwLock<Option<tokio::task::AbortHandle>>>,
}

impl Struct {
	/// Create a manager for `AppState`: expand and create the cache
	/// directory, build a secured HTTP client with the configured timeout,
	/// and install the default token bucket (100 MB/s, 5x burst) and
	/// concurrency limiter (5 permits). Marks the `downloader` service
	/// `Running`.
	///
	/// # Errors
	///
	/// Returns `AirError::Configuration` when the cache path is empty or the
	/// directory cannot be created, `Network` when the HTTP client cannot be
	/// built, and `Internal` when the service status update fails.
	pub async fn new(AppState:Arc<AppState>) -> Result<Self> {
		let config = AppState.GetConfiguration().await.Downloader.clone();

		// Expand and validate cache directory path
		let CacheDirectory =
			ConfigurationManager::Struct::ExpandPath(&config.CacheDirectory)?;

		// Clone CacheDirectory before moving
		let CacheDirectoryClone = CacheDirectory.clone();

		// Clone for struct init (PascalCase field name)
		let CacheDirectoryCloneForInit = CacheDirectoryClone.clone();

		// Create cache directory if it doesn't exist
		tokio::fs::create_dir_all(&CacheDirectory).await.map_err(|e| {
			AirError::Configuration(format!(
				"Failed to create cache directory: {}",
				e
			))
		})?;

		// Create HTTP client with connection pooling and timeouts
		let client = Self::BuildHttpClient(config.DownloadTimeoutSecs)?;

		// Global limit semaphore: not acquired by the transfer path, only
		// replaced by SetBandwidthLimit.
		let BandwidthLimiter = Arc::new(Semaphore::new(100));

		// Token bucket for precise bandwidth throttling (default: 100 MB/s)
		let TokenBucket =
			Arc::new(RwLock::new(TokenBucket::new(100 * 1024 * 1024, 5.0)));

		// Concurrent download limiter (max 5 parallel downloads)
		let ConcurrentLimiter = Arc::new(Semaphore::new(5));

		let manager = Self {
			ActiveDownloads:Arc::new(BBTreeMap::new()),

			AppState,

			BackgroundTask:Arc::new(RwLock::new(None)),

			BandwidthLimiter,

			CacheDirectory:CacheDirectoryCloneForInit,

			ChecksumVerifier:Arc::new(
				crate::Security::ChecksumVerifier::Struct::New(),
			),

			ConcurrentLimiter,

			DownloadQueue:Arc::new(RwLock::new(VecDeque::new())),

			TokenBucket,

			client:Arc::new(RwLock::new(client)),

			ClientTimeoutSecs:Arc::new(AtomicU64::new(
				config.DownloadTimeoutSecs,
			)),

			statistics:Arc::new(RwLock::new(DownloadStatistics::default())),
		};

		// Initialize service status
		manager
			.AppState
			.UpdateServiceStatus(
				"downloader",
				crate::ApplicationState::ServiceStatus::Enum::Running,
			)
			.await
			.map_err(|e| AirError::Internal(e.to_string()))?;

		dev_log!(
			"update",
			"[DownloadManager] Initialized with cache directory: {}",
			CacheDirectory.display()
		);

		Ok(manager)
	}

	/// Build a secured HTTP client with connection pooling and `TimeoutSecs`
	/// request timeout.
	fn BuildHttpClient(TimeoutSecs:u64) -> Result<reqwest::Client> {
		let dns_port = crate::HTTP::DNSPort();

		crate::HTTP::SecuredClientBuilder(dns_port)
			.map_err(|e| {
				AirError::Network(format!(
					"Failed to create HTTP client: {}",
					e
				))
			})?
			.timeout(Duration::from_secs(TimeoutSecs))
			.connect_timeout(Duration::from_secs(30))
			.pool_idle_timeout(Duration::from_secs(90))
			.pool_max_idle_per_host(10)
			.tcp_keepalive(Duration::from_secs(60))
			.user_agent("Land-AirDownloader/0.0.1")
			.build()
			.map_err(|e| {
				AirError::Network(format!("Failed to build HTTP client: {}", e))
			})
	}

	/// Return an HTTP client for the live `Downloader.DownloadTimeoutSecs`,
	/// rebuilding the cached client when the configured timeout changed.
	async fn CurrentClient(&self) -> Result<reqwest::Client> {
		let TimeoutSecs = self
			.AppState
			.GetConfiguration()
			.await
			.Downloader
			.DownloadTimeoutSecs;

		if self.ClientTimeoutSecs.load(Ordering::Acquire) == TimeoutSecs {
			return Ok(self.client.read().await.clone());
		}

		let NewClient = Self::BuildHttpClient(TimeoutSecs)?;

		*self.client.write().await = NewClient.clone();

		self.ClientTimeoutSecs.store(TimeoutSecs, Ordering::Release);

		Ok(NewClient)
	}

	/// Return the live downloader cache directory, expanding the configured
	/// `Downloader.CacheDirectory` and creating it when missing.
	async fn CurrentCacheDirectory(&self) -> Result<PathBuf> {
		let config = self.AppState.GetConfiguration().await.Downloader.clone();

		let CacheDirectory =
			ConfigurationManager::Struct::ExpandPath(&config.CacheDirectory)?;

		if !CacheDirectory.exists() {
			tokio::fs::create_dir_all(&CacheDirectory).await.map_err(|e| {
				AirError::Configuration(format!(
					"Failed to create cache directory: {}",
					e
				))
			})?;
		}

		Ok(CacheDirectory)
	}

	/// Download `url` to `DestinationPath`, verifying against `checksum` when
	/// non-empty. Delegates to `DownloadFileWithConfig` with the live
	/// `Downloader.MaxRetries` and `Downloader.DownloadTimeoutSecs`.
	///
	/// # Errors
	///
	/// Propagates `DownloadFileWithConfig`'s error.
	pub async fn DownloadFile(
		&self,

		url:String,

		DestinationPath:String,

		checksum:String,
	) -> Result<DownloadResult> {
		let Live = self.AppState.GetConfiguration().await.Downloader.clone();

		self.DownloadFileWithConfig(DownloadConfig {
			checksum,
			destination:DestinationPath,
			MaxRetries:Live.MaxRetries,
			TimeoutSecs:Live.DownloadTimeoutSecs,
			url,
			..Default::default()
		})
		.await
	}

	/// Run the full download for `config`: sanitise the URL, resolve the
	/// destination (cache directory when empty), validate the path, register
	/// the download, check disk space when enabled, create parent
	/// directories, then download with retry. Marks the download `Completed`
	/// on success or `Failed` on error, removing the destination file on
	/// failure, and updates the statistics.
	///
	/// # Errors
	///
	/// Returns `AirError::Network` for an invalid URL, `Configuration` for an
	/// empty or invalid destination, `FileSystem` for path or directory
	/// failures, and whatever the download attempt returned.
	pub async fn DownloadFileWithConfig(
		&self,

		config:DownloadConfig,
	) -> Result<DownloadResult> {
		// Honour the live `Downloader.Enabled` gate: a disabled downloader
		// refuses new work instead of continuing from startup configuration.
		if !self.AppState.GetConfiguration().await.Downloader.Enabled {
			return Err(AirError::Configuration(
				"Downloader is disabled in the live configuration".to_string(),
			));
		}

		// Validate and sanitise the URL
		let SanitizedURL = Self::ValidateAndSanitizeURL(&config.url)?;

		// Assign a request id for tracking
		let DownloadID = Utility::GenerateRequestID();

		dev_log!(
			"update",
			"[DownloadManager] Starting download [ID: {}] - URL: {}",
			DownloadID,
			SanitizedURL
		);

		// A sanitised URL cannot be empty; kept as a guard at the call site.
		if SanitizedURL.is_empty() {
			return Err(AirError::Network("URL cannot be empty".to_string()));
		}

		// Expand and validate destination path
		let Destination = if config.destination.is_empty() {
			// Generate filename from URL
			let Filename = SanitizedURL
				.split('/')
				.last()
				.and_then(|s| s.split('?').next())
				.unwrap_or("download.bin");

			self.CurrentCacheDirectory().await?.join(Filename)
		} else {
			ConfigurationManager::Struct::ExpandPath(&config.destination)?
		};

		// Defensive: Validate file path security
		Utility::ValidateFilePath(Destination.to_str().ok_or_else(|| {
			AirError::Configuration("Invalid destination path".to_string())
		})?)?;

		// Prepare download metadata
		let ExpectedChecksum = if config.checksum.is_empty() {
			None
		} else {
			Some(config.checksum.clone())
		};

		// Register download in tracking system
		self.RegisterDownload(
			&DownloadID,
			&SanitizedURL,
			&Destination,
			ExpectedChecksum.clone(),
		)
		.await?;

		// Defensive: Validate disk space before download
		if config.ValidateDiskSpace {
			match config.MaxFileSize {
				Some(MaxSize) => {
					self.ValidateDiskSpace(
						&SanitizedURL,
						&Destination,
						MaxSize * 2,
					)
					.await?;
				},

				None => {
					self.ValidateDiskSpace(
						&SanitizedURL,
						&Destination,
						1024 * 1024 * 1024,
					)
					.await?; // Default 1GB check
				},
			}
		}

		// Create destination directory if it doesn't exist
		match Destination.parent() {
			Some(Parent) => {
				tokio::fs::create_dir_all(Parent).await.map_err(|e| {
					AirError::FileSystem(format!(
						"Failed to create destination directory: {}",
						e
					))
				})?;
			},

			None => {},
		}

		let StartTime = Instant::now();

		// Execute download with full resilience
		let Result = self
			.DownloadWithRetry(
				&DownloadID,
				&SanitizedURL,
				&Destination,
				&config,
			)
			.await;

		let Duration = StartTime.elapsed();

		match Result {
			Ok(mut FileInfo) => {
				FileInfo.duration = Duration;

				// Update statistics
				self.UpdateStatistics(true, FileInfo.size, Duration).await;

				self.UpdateDownloadStatus(
					&DownloadID,
					DownloadState::Completed,
					Some(100.0),
					None,
				)
				.await?;

				dev_log!(
					"update",
					"[DownloadManager] Download completed [ID: {}] - Size: {} \
					 bytes in {:.2}s ({:.2} MB/s)",
					DownloadID,
					FileInfo.size,
					Duration.as_secs_f64(),
					FileInfo.size as f64 / 1_048_576.0 / Duration.as_secs_f64()
				);

				Ok(FileInfo)
			},

			Err(E) => {
				// Update statistics
				self.UpdateStatistics(false, 0, Duration).await;

				self.UpdateDownloadStatus(
					&DownloadID,
					DownloadState::Failed,
					None,
					Some(E.to_string()),
				)
				.await?;

				// Defensive: Clean up partial/failed download
				if Destination.exists() {
					let _ = tokio::fs::remove_file(&Destination).await;

					dev_log!(
						"update",
						"warn: [DownloadManager] Cleaned up failed download: \
						 {}",
						Destination.display()
					);
				}

				dev_log!(
					"update",
					"error: [DownloadManager] Download failed [ID: {}] - \
					 Error: {}",
					DownloadID,
					E
				);

				Err(E)
			},
		}
	}

	/// Trim `url`, reject it when empty, unparseable, not `http`/`https` or
	/// without a host, drop any password, and return the string form.
	///
	/// In release builds only, `localhost`, `127.0.0.1`, `::1`, `192.168.*`,
	/// `10.*` and `172.16.*` hosts are refused.
	///
	/// # Errors
	///
	/// Returns `AirError::Network` for each rejected form.
	fn ValidateAndSanitizeURL(url:&str) -> Result<String> {
		let url = url.trim();

		// Check for empty URL
		if url.is_empty() {
			return Err(AirError::Network("URL cannot be empty".to_string()));
		}

		// Parse URL to validate format
		let parsed = url::Url::parse(url).map_err(|e| {
			AirError::Network(format!("Invalid URL format: {}", e))
		})?;

		// Validate scheme (only allow http and https)
		match parsed.scheme() {
			"http" | "https" => (),

			scheme => {
				return Err(AirError::Network(format!(
					"Unsupported URL scheme: '{}'. Only http and https are \
					 allowed.",
					scheme
				)));
			},
		}

		// Ensure we have a host
		if parsed.host().is_none() {
			return Err(AirError::Network(
				"URL must have a valid host".to_string(),
			));
		}

		// Block localhost and private network if in production
		#[cfg(debug_assertions)]
		{

			// Allow localhost in debug mode
		}

		#[cfg(not(debug_assertions))]
		{
			match parsed.host_str() {
				Some(host) => {
					if host == "localhost"
						|| host == "127.0.0.1"
						|| host == "::1"
					{
						return Err(AirError::Network(
							"Localhost addresses are not allowed".to_string(),
						));
					}

					if host.starts_with("192.168.")
						|| host.starts_with("10.")
						|| host.starts_with("172.16.")
					{
						return Err(AirError::Network(
							"Private network addresses are not allowed"
								.to_string(),
						));
					}
				},

				None => {},
			}
		}

		// Drop the password from the URL
		let mut sanitized = parsed.clone();

		// Remove password from URL
		if sanitized.password().is_some() {
			sanitized.set_password(Some("")).ok();
		}

		Ok(sanitized.to_string())
	}

	/// Check that the mount point holding `destination` has at least
	/// `RequiredBytes` free; a failed stat call is logged and treated as
	/// sufficient. On platforms other than Unix and Windows the check is
	/// logged as unavailable.
	///
	/// # Errors
	///
	/// Returns `AirError::FileSystem` when the current directory, mount point
	/// or destination path cannot be resolved, or when free space is below
	/// `RequiredBytes`.
	async fn ValidateDiskSpace(
		&self,

		url:&str,

		destination:&Path,

		RequiredBytes:u64,
	) -> Result<()> {
		// Get destination path
		let DestPath = if destination.is_absolute() {
			destination.to_path_buf()
		} else {
			std::env::current_dir()
				.map_err(|e| {
					AirError::FileSystem(format!(
						"Failed to get current directory: {}",
						e
					))
				})?
				.join(destination)
		};

		// Find the mount point
		let MountPoint = self.FindMountPoint(&DestPath)?;

		// Platform-specific free-space check follows.
		dev_log!(
			"update",
			"[DownloadManager] Validating disk space for URL {} (requires {} \
			 bytes) on mount point: {}",
			url,
			RequiredBytes,
			MountPoint.display()
		);

		#[cfg(unix)]
		{
			match self.GetDiskStatvfs(&MountPoint) {
				Ok((AvailableBytes, TotalBytes)) => {
					if AvailableBytes < RequiredBytes {
						dev_log!(
							"update",
							"warn: [DownloadManager] Insufficient disk space: \
							 {} bytes available, {} bytes required",
							AvailableBytes,
							RequiredBytes
						);

						return Err(AirError::FileSystem(format!(
							"Insufficient disk space: {} bytes available, {} \
							 bytes required",
							AvailableBytes, RequiredBytes
						)));
					}

					dev_log!(
						"update",
						"[DownloadManager] Sufficient disk space: {} bytes \
						 available, {} bytes required (total: {})",
						AvailableBytes,
						RequiredBytes,
						TotalBytes
					);
				},

				Err(e) => {
					dev_log!(
						"update",
						"warn: [DownloadManager] Failed to check disk space: \
						 {}, proceeding anyway",
						e
					);
				},
			}
		}

		#[cfg(windows)]
		{
			match self.GetDiskSpaceWindows(&MountPoint) {
				Ok(AvailableBytes) => {
					if AvailableBytes < RequiredBytes {
						dev_log!(
							"update",
							"warn: [DownloadManager] Insufficient disk space: \
							 {} bytes available, {} bytes required",
							AvailableBytes,
							RequiredBytes
						);

						return Err(AirError::FileSystem(format!(
							"Insufficient disk space: {} bytes available, {} \
							 bytes required",
							AvailableBytes, RequiredBytes
						)));
					}

					dev_log!(
						"update",
						"[DownloadManager] Sufficient disk space: {} bytes \
						 available, {} bytes required",
						AvailableBytes,
						RequiredBytes
					);
				},

				Err(e) => {
					dev_log!(
						"update",
						"warn: [DownloadManager] Failed to check disk space: \
						 {}, proceeding anyway",
						e
					);
				},
			}
		}

		#[cfg(not(any(unix, windows)))]
		{
			dev_log!(
				"update",
				"warn: [DownloadManager] Disk space validation not available \
				 on this platform"
			);
		}

		Ok(())
	}

	/// Call `statvfs` on `path` and return `(available_bytes, total_bytes)`.
	///
	/// # Errors
	///
	/// Returns `AirError::FileSystem` when the path cannot be converted to a C
	/// string or `statvfs` fails.
	#[cfg(unix)]
	fn GetDiskStatvfs(&self, path:&Path) -> Result<(u64, u64)> {
		use std::{ffi::CString, os::unix::ffi::OsStrExt};

		dev_log!(
			"update",
			"[DownloadManager] Checking disk space at: {}",
			path.display()
		);

		// Convert path to C string
		let path_cstr =
			CString::new(path.as_os_str().as_bytes()).map_err(|e| {
				AirError::FileSystem(format!(
					"Failed to convert path to C string: {}",
					e
				))
			})?;

		// Call statvfs
		let mut stat:libc::statvfs = unsafe { std::mem::zeroed() };

		let result = unsafe { libc::statvfs(path_cstr.as_ptr(), &mut stat) };

		if result != 0 {
			return Err(AirError::FileSystem(format!(
				"Failed to get disk stats: {}",
				std::io::Error::last_os_error()
			)));
		}

		// Calculate available and total space
		let fragment_size = stat.f_frsize as u64;

		let available_bytes = fragment_size * stat.f_bavail as u64;

		let total_bytes = fragment_size * stat.f_blocks as u64;

		dev_log!(
			"update",
			"[DownloadManager] Disk space at {}: {} bytes available, {} bytes \
			 total",
			path.display(),
			available_bytes,
			total_bytes
		);

		Ok((available_bytes, total_bytes))
	}

	/// Return the free bytes available on the volume holding `path` through
	/// `GetDiskFreeSpaceExW`.
	///
	/// # Errors
	///
	/// Returns `AirError::FileSystem` when the Win32 call reports failure.
	#[cfg(windows)]
	fn GetDiskSpaceWindows(&self, path:&Path) -> Result<u64> {
		use std::os::windows::ffi::OsStrExt;

		use windows::Win32::Storage::FileSystem::GetDiskFreeSpaceExW;

		dev_log!(
			"update",
			"[DownloadManager] Checking disk space at: {}",
			path.display()
		);

		// Convert path to UTF-16 string
		let path_str:Vec<u16> =
			path.as_os_str().encode_wide().chain(std::iter::once(0)).collect();

		let mut free_bytes_available:u64 = 0;

		let mut total_bytes:u64 = 0;

		let mut total_free_bytes:u64 = 0;

		let result = unsafe {
			GetDiskFreeSpaceExW(
				windows::core::PCWSTR(path_str.as_ptr()),
				Some(&mut free_bytes_available as *mut u64),
				Some(&mut total_bytes as *mut u64),
				Some(&mut total_free_bytes as *mut u64),
			)
		};

		if let Err(error) = result {
			return Err(AirError::FileSystem(format!(
				"Failed to get disk space: {}",
				error
			)));
		}

		dev_log!(
			"update",
			"[DownloadManager] Disk space at {}: {} bytes available, {} bytes \
			 total",
			path.display(),
			free_bytes_available,
			total_bytes
		);

		Ok(free_bytes_available)
	}

	/// Walk up from `path` until the device id changes and return that
	/// directory; on Windows return the drive root and on other targets
	/// return `path`.
	///
	/// # Errors
	///
	/// Returns `AirError::FileSystem` when `path` cannot be canonicalised or
	/// its metadata cannot be read. `canonicalize` requires `path` to exist.
	fn FindMountPoint(&self, path:&Path) -> Result<PathBuf> {
		#[cfg(unix)]
		{
			let mut current = path.canonicalize().map_err(|e| {
				AirError::FileSystem(format!(
					"Failed to canonicalize path: {}",
					e
				))
			})?;

			loop {
				if current.as_os_str().is_empty() || current == Path::new("/") {
					return Ok(PathBuf::from("/"));
				}

				let metadata = std::fs::metadata(&current).map_err(|e| {
					AirError::FileSystem(format!(
						"Failed to get metadata: {}",
						e
					))
				})?;

				// Check if device ID changes (indicates mount point)
				#[cfg(unix)]
				let CurrentDevice = {
					use std::os::unix::fs::MetadataExt;

					metadata.dev()
				};

				#[cfg(not(unix))]
				// Dummy value for non-unix systems
				let CurrentDevice = 0u64;

				let parent = current.parent();

				match parent {
					Some(parent_path) => {
						let ParentMetadata = std::fs::metadata(parent_path)
							.map_err(|e| {
								AirError::FileSystem(format!(
									"Failed to get parent metadata: {}",
									e
								))
							})?;

						#[cfg(unix)]
						let ParentDevice = {
							use std::os::unix::fs::MetadataExt;

							ParentMetadata.dev()
						};

						#[cfg(not(unix))]
						// Dummy value for non-unix systems
						let ParentDevice = 0u64;

						if ParentDevice != CurrentDevice {
							return Ok(current);
						}
					},

					None => {
						return Ok(current);
					},
				}

				current.pop();
			}
		}

		#[cfg(windows)]
		{
			// Windows: Get drive letter
			let PathStr = path.to_string_lossy();

			if PathStr.len() >= 3 && PathStr.chars().nth(1) == Some(':') {
				return Ok(PathBuf::from(&PathStr[..3]));
			}

			Ok(PathBuf::from("C:\\"))
		}

		#[cfg(not(any(unix, windows)))]
		{
			Ok(path.to_path_buf())
		}
	}

	/// Download with retry and a circuit breaker: build a retry policy from
	/// `config.MaxRetries`, check the breaker and cancellation state before
	/// each attempt, run `PerformDownload`, verify the checksum when one is
	/// configured, and retry on failure or checksum mismatch up to
	/// `config.MaxRetries` with `RetryManager` delays.
	///
	/// The breaker is created per call, so it cannot carry state across
	/// downloads.
	///
	/// # Errors
	///
	/// Returns `AirError::Network` when the breaker is open and recovery
	/// fails, the download is cancelled, a checksum mismatch outlasts the
	/// retries, or the last attempt fails.
	async fn DownloadWithRetry(
		&self,

		DownloadID:&str,

		url:&str,

		destination:&PathBuf,

		config:&DownloadConfig,
	) -> Result<DownloadResult> {
		let RetryPolicy = crate::Resilience::Retry::RetryPolicy {
			BackoffMultiplier:2.0,

			BudgetPerMinute:100,

			ErrorClassification:std::collections::HashMap::new(),

			InitialIntervalMs:1000,

			JitterFactor:0.1,

			MaxIntervalMs:32000,

			MaxRetries:config.MaxRetries,
		};

		let RetryManager =
			crate::Resilience::Retry::RetryManager::new(RetryPolicy.clone());

		let CircuitBreaker = crate::Resilience::CircuitBreaker::CircuitBreaker::new(
			"downloader".to_string(),

			crate::Resilience::CircuitBreakerConfig::CircuitBreakerConfig::default(),
		);

		let mut attempt = 0;

		loop {
			// Check circuit breaker state
			if CircuitBreaker.GetState().await
				== crate::Resilience::CircuitState::Enum::Open
			{
				A!(Guard(
					CircuitBreaker.AttemptRecovery().await,
					AirError::Network(
						"Circuit breaker is open, too many recent failures"
							.to_string()
					)
				));
			}

			// Check for cancellation before attempting download
			match self.GetDownloadStatus(DownloadID).await {
				Some(status) => {
					if status.status == DownloadState::Cancelled {
						return Err(AirError::Network(
							"Download cancelled".to_string(),
						));
					}
				},

				None => {},
			}

			match self
				.PerformDownload(DownloadID, url, destination, config)
				.await
			{
				Ok(file_info) => {
					// Verify checksum if provided
					match ExpectedChecksumFromConfig(config) {
						Some(ref ExpectedChecksum) => {
							self.UpdateDownloadStatus(
								DownloadID,
								DownloadState::Verifying,
								Some(100.0),
								None,
							)
							.await?;

							match self
								.VerifyChecksum(destination, ExpectedChecksum)
								.await
							{
								Err(e) => {
									dev_log!(
										"update",
										"warn: [DownloadManager] Checksum \
										 verification failed [ID: {}]: {}",
										DownloadID,
										e
									);

									CircuitBreaker.RecordFailure().await;

									if attempt < config.MaxRetries
										&& RetryManager
											.CanRetry("downloader")
											.await
									{
										attempt += 1;

										let delay = RetryManager
											.CalculateRetryDelay(attempt);

										dev_log!(
											"update",
											"[DownloadManager] Retrying \
											 download [ID: {}] (attempt \
											 {}/{}) after {:?}",
											DownloadID,
											attempt + 1,
											config.MaxRetries + 1,
											delay
										);

										tokio::time::sleep(delay).await;

										continue;
									} else {
										return Err(AirError::Network(
											format!(
												"Checksum verification failed \
												 after {} retries: {}",
												attempt, e
											),
										));
									}
								},

								Ok(_) => {},
							}
						},

						None => {},
					}

					CircuitBreaker.RecordSuccess().await;

					return Ok(file_info);
				},

				Err(e) => {
					CircuitBreaker.RecordFailure().await;

					if attempt < config.MaxRetries
						&& RetryManager.CanRetry("downloader").await
					{
						attempt += 1;

						dev_log!(
							"update",
							"warn: [DownloadManager] Download failed [ID: \
							 {}], retrying (attempt {}/{}): {}",
							DownloadID,
							attempt + 1,
							config.MaxRetries + 1,
							e
						);

						tokio::time::sleep(
							RetryManager.CalculateRetryDelay(attempt),
						)
						.await;
					} else {
						return Err(e);
					}
				},
			}
		}
	}

	/// Perform one streamed download: take a concurrency permit, mark
	/// `Downloading`, resume from an existing `.tmp` file with a `Range`
	/// header, stream chunks into the temp file (honouring `Paused` and
	/// `Cancelled`), throttle through the token bucket, then rename to
	/// `destination`, compute and store the SHA-256, and return the result.
	///
	/// The returned `DownloadResult` has `duration` zero and `AverageRate`
	/// zero; the caller fills `duration`.
	///
	/// # Errors
	///
	/// Returns `AirError::Internal` when no concurrency permit is available,
	/// `Network` for a failed request, non-success status, cancelled state or
	/// stream error, and `FileSystem` when the temp file cannot be opened,
	/// written, flushed or renamed.
	async fn PerformDownload(
		&self,

		DownloadID:&str,

		url:&str,

		destination:&PathBuf,

		config:&DownloadConfig,
	) -> Result<DownloadResult> {
		// Acquire concurrent download permit
		let _concurrent_permit =
			self.ConcurrentLimiter.acquire().await.map_err(|e| {
				AirError::Internal(format!(
					"Failed to acquire download permit: {}",
					e
				))
			})?;

		self.UpdateDownloadStatus(
			DownloadID,
			DownloadState::Downloading,
			Some(0.0),
			None,
		)
		.await?;

		// Create temporary file for atomic commit
		let TempDestination = destination.with_extension("tmp");

		// Support resume by checking existing file size
		let mut ExistingSize:u64 = 0;

		if TempDestination.exists() {
			match tokio::fs::metadata(&TempDestination).await {
				Ok(metadata) => {
					ExistingSize = metadata.len();

					dev_log!(
						"update",
						"[DownloadManager] Resuming download from {} bytes",
						ExistingSize
					);
				},

				Err(_) => {},
			}
		}

		// Build request with Range header for resume
		let Client = self.CurrentClient().await?;

		let mut req = Client
			.get(url)
			.timeout(Duration::from_secs(config.TimeoutSecs));

		if ExistingSize > 0 {
			req = req.header(
				reqwest::header::RANGE,
				format!("bytes={}-", ExistingSize),
			);

			// Resume only when the remote resource still exists.
			req = req.header(reqwest::header::IF_MATCH, "*");
		}

		let response = req.send().await.map_err(|e| {
			AirError::Network(format!("Failed to start download: {}", e))
		})?;

		// The response already follows redirects; log the final URL when it
		// differs from the requested one.
		let FinalURL = response.url().clone();

		let response = if FinalURL.as_str() != url {
			dev_log!("update", "[DownloadManager] Redirected to: {}", FinalURL);

			response
		} else {
			response
		};

		// Validate response status
		let StatusCode = response.status();

		if !StatusCode.is_success()
			&& StatusCode != reqwest::StatusCode::PARTIAL_CONTENT
		{
			return Err(AirError::Network(format!(
				"Download failed with status: {}",
				StatusCode
			)));
		}

		// Get total size (handle both fresh and resume scenarios)
		let TotalSize = match response.content_length() {
			Some(cl) => {
				if StatusCode == reqwest::StatusCode::PARTIAL_CONTENT {
					cl + ExistingSize
				} else {
					cl
				}
			},

			None => 0,
		};

		// Defensive: Validate file size if max size specified
		match config.MaxFileSize {
			Some(max_size) => {
				if TotalSize > 0 && TotalSize > max_size {
					return Err(AirError::Network(format!(
						"File too large: {} bytes exceeds maximum allowed \
						 size: {} bytes",
						TotalSize, max_size
					)));
				}
			},

			None => {},
		}

		// Open file in append mode if resuming
		let mut file = tokio::fs::OpenOptions::new()
			.create(true)
			.append(true)
			.open(&TempDestination)
			.await
			.map_err(|e| {
				AirError::FileSystem(format!(
					"Failed to open destination file: {}",
					e
				))
			})?;

		use tokio::io::AsyncWriteExt;
		use futures_util::StreamExt;

		let mut downloaded = ExistingSize;

		let mut LastProgressUpdate = Instant::now();

		let BytesStream = response.bytes_stream();

		tokio::pin!(BytesStream);

		while let Some(result) = BytesStream.next().await {
			// Check for pause/cancel before processing chunk
			match self.GetDownloadStatus(DownloadID).await {
				Some(status) => {
					match status.status {
						DownloadState::Cancelled => {
							// Clean up temporary file
							let _ =
								tokio::fs::remove_file(&TempDestination).await;

							return Err(AirError::Network(
								"Download cancelled".to_string(),
							));
						},

						DownloadState::Paused => {
							// Wait until resumed or cancelled
							loop {
								tokio::time::sleep(Duration::from_millis(250))
									.await;

								match self.GetDownloadStatus(DownloadID).await {
									Some(s) => {
										match s.status {
											DownloadState::Paused => continue,

											DownloadState::Cancelled => {
												let _ = tokio::fs::remove_file(
													&TempDestination,
												)
												.await;

												return Err(AirError::Network(
													"Download cancelled"
														.to_string(),
												));
											},

											_ => {
												dev_log!(
													"update",
													"[DownloadManager] \
													 Resuming paused download \
													 [ID: {}]",
													DownloadID
												);

												break;
											},
										}
									},

									None => {
										break;
									},
								}
							}
						},

						_ => {},
					}
				},

				None => {},
			}

			match result {
				Ok(chunk) => {
					// Apply bandwidth throttling using token bucket
					let ChunkSize = chunk.len();

					{
						let mut bucket = self.TokenBucket.write().await;

						match bucket.consume(ChunkSize as u64).await {
							Err(e) => {
								dev_log!(
									"update",
									"warn: [DownloadManager] Bandwidth \
									 throttling error: {}, continuing anyway",
									e
								);
							},

							Ok(_) => {},
						}
					}

					file.write_all(&chunk).await.map_err(|e| {
						AirError::FileSystem(format!(
							"Failed to write file: {}",
							e
						))
					})?;

					downloaded += ChunkSize as u64;

					// Update progress (throttled to avoid excessive updates)
					if LastProgressUpdate.elapsed() > Duration::from_millis(500)
					{
						LastProgressUpdate = Instant::now();

						if TotalSize > 0 {
							self.UpdateDownloadStatus(
								DownloadID,
								DownloadState::Downloading,
								Some(
									(downloaded as f32 / TotalSize as f32)
										* 100.0,
								),
								None,
							)
							.await?;
						}

						// Calculate and update download rate
						let rate = self
							.CalculateDownloadRate(DownloadID, downloaded)
							.await;

						self.UpdateDownloadRate(DownloadID, rate).await;
					}
				},

				Err(e) => {
					// Defensive: Check if this is a timeout
					if e.is_timeout() || e.is_connect() {
						dev_log!(
							"update",
							"warn: [DownloadManager] Connection/timeout \
							 error, may retry: {}",
							e
						);

						return Err(AirError::Network(format!(
							"Network error: {}",
							e
						)));
					}

					return Err(AirError::Network(format!(
						"Failed to read response: {}",
						e
					)));
				},
			}
		}

		// Final progress update
		self.UpdateDownloadStatus(
			DownloadID,
			DownloadState::Downloading,
			Some(100.0),
			None,
		)
		.await?;

		// Flush file to ensure all data is written
		file.flush().await.map_err(|e| {
			AirError::FileSystem(format!("Failed to flush file: {}", e))
		})?;

		// Atomic rename from temp to final destination
		tokio::fs::rename(&TempDestination, destination).await.map_err(
			|e| {
				AirError::FileSystem(format!(
					"Failed to commit download: {}",
					e
				))
			},
		)?;

		// Calculate checksum for verification
		let checksum = self.CalculateChecksum(destination).await?;

		// Update status with final checksum
		self.UpdateActualChecksum(DownloadID, &checksum).await;

		Ok(DownloadResult {
			AverageRate:0,
			checksum,
			duration:Duration::from_secs(0),
			path:A!(destination |> Lossy),
			size:downloaded,
		})
	}

	/// Compare the SHA-256 of `FilePath` with `ExpectedChecksum`, ignoring
	/// case and a leading `sha256:` on the expected value.
	///
	/// # Errors
	///
	/// Returns `AirError::FileSystem` when the file does not exist or cannot
	/// be hashed, and `AirError::Network` on a mismatch.
	pub async fn VerifyChecksum(
		&self,

		FilePath:&PathBuf,

		ExpectedChecksum:&str,
	) -> Result<()> {
		// Defensive: Validate input file exists
		let Missing = AirError::FileSystem(format!(
			"File not found for checksum verification: {}",
			FilePath.display()
		));

		A!(Guard(FilePath.exists(), Missing));

		let ActualChecksum =
			self.ChecksumVerifier.CalculateSha256(FilePath).await?;

		// Normalize checksums (handle case-insensitivity, remove prefix, etc.)
		let NormalizedExpected =
			ExpectedChecksum.trim().to_lowercase().replace("sha256:", "");

		let NormalizedActual = ActualChecksum.trim().to_lowercase();

		if NormalizedActual != NormalizedExpected {
			dev_log!(
				"update",
				"error: [DownloadManager] Checksum mismatch for {}: expected \
				 {}, got {}",
				FilePath.display(),
				NormalizedExpected,
				NormalizedActual
			);

			return Err(AirError::Network(format!(
				"Checksum verification failed: expected {}, got {}",
				NormalizedExpected, NormalizedActual
			)));
		}

		dev_log!(
			"update",
			"[DownloadManager] Checksum verified for file: {}",
			FilePath.display()
		);

		Ok(())
	}

	/// Return the SHA-256 hex digest of `FilePath` through the checksum
	/// verifier.
	///
	/// # Errors
	///
	/// Returns `AirError::FileSystem` when the file does not exist or cannot
	/// be hashed.
	pub async fn CalculateChecksum(&self, FilePath:&PathBuf) -> Result<String> {
		// Defensive: Validate input file exists
		let Missing = AirError::FileSystem(format!(
			"File not found for checksum calculation: {}",
			FilePath.display()
		));

		A!(Guard(FilePath.exists(), Missing));

		self.ChecksumVerifier.CalculateSha256(FilePath).await
	}

	/// Insert a `Pending` status for `DownloadID`, stamp `StartedAt` and
	/// increment `ActiveDownloads`.
	///
	/// # Errors
	///
	/// Never returns `Err` today; the `Result` is kept for the call site.
	async fn RegisterDownload(
		&self,

		DownloadID:&str,

		url:&str,

		destination:&PathBuf,

		ExpectedChecksum:Option<String>,
	) -> Result<()> {
		let mut stats = self.statistics.write().await;

		stats.ActiveDownloads += 1;

		drop(stats);

		let _ = self.ActiveDownloads.insert(
			DownloadID.to_string(),
			DownloadStatus {
				ActualChecksum:None,
				ChunksCompleted:0,
				CompletedAt:None,
				DownloadID:DownloadID.to_string(),
				DownloadRateBytesPerSec:0,
				ExpectedChecksum:ExpectedChecksum.clone(),
				StartedAt:Some(chrono::Utc::now()),
				TotalChunks:1,
				TotalSize:0,
				destination:destination.clone(),
				downloaded:0,
				error:None,
				progress:0.0,
				status:DownloadState::Pending,
				url:url.to_string(),
			},
		);

		Ok(())
	}

	/// Update the tracked entry for `DownloadID`: set `status`, `progress`
	/// when given and `error`, and stamp `CompletedAt` for `Completed` or
	/// `Failed`. An unknown id is ignored.
	///
	/// # Errors
	///
	/// Never returns `Err` today; the `Result` is kept for the call site.
	async fn UpdateDownloadStatus(
		&self,

		DownloadID:&str,

		status:DownloadState,

		progress:Option<f32>,

		error:Option<String>,
	) -> Result<()> {
		self.ActiveDownloads.update(DownloadID, |_, download| {
			if status == DownloadState::Completed
				|| status == DownloadState::Failed
			{
				download.CompletedAt = Some(chrono::Utc::now());
			}

			download.status = status;

			match progress {
				Some(progress) => {
					download.progress = progress;
				},

				None => {},
			}

			download.error = error;
		});

		Ok(())
	}

	/// Store `rate` as `DownloadRateBytesPerSec` on the tracked entry.
	async fn UpdateDownloadRate(&self, DownloadID:&str, rate:u64) {
		self.ActiveDownloads.update(DownloadID, |_, download| {
			download.DownloadRateBytesPerSec = rate;
		});
	}

	/// Store `checksum` as `ActualChecksum` on the tracked entry.
	async fn UpdateActualChecksum(&self, DownloadID:&str, checksum:&str) {
		self.ActiveDownloads.update(DownloadID, |_, download| {
			download.ActualChecksum = Some(checksum.to_string());
		});
	}

	/// Return `CurrentBytes` divided by whole seconds since `StartedAt`, or
	/// `0` when the entry has no start time or less than one second has
	/// passed.
	async fn CalculateDownloadRate(
		&self,

		DownloadID:&str,

		CurrentBytes:u64,
	) -> u64 {
		let mut Rate = 0u64;

		let _ = self.ActiveDownloads.read(DownloadID, |_, download| {
			match download.StartedAt {
				Some(StartedAt) => {
					let elapsed =
						chrono::Utc::now().signed_duration_since(StartedAt);

					let ElapsedSecs = elapsed.num_seconds() as u64;

					if ElapsedSecs > 0 {
						Rate = CurrentBytes / ElapsedSecs;
					}
				},

				None => {},
			}
		});

		Rate
	}

	/// Fold one finished download into the statistics: on success add bytes
	/// and time, recompute `AverageDownloadRate` and raise
	/// `PeakDownloadRate` when the rate is higher; on failure count a failed
	/// download. Increment `TotalDownloads` and decrement `ActiveDownloads`.
	async fn UpdateStatistics(
		&self,

		success:bool,

		bytes:u64,

		duration:Duration,
	) {
		let mut stats = self.statistics.write().await;

		if success {
			stats.SuccessfulDownloads += 1;

			stats.TotalBytesDownloaded += bytes;

			stats.TotalDownloadTimeSecs += duration.as_secs_f64();

			if stats.TotalDownloadTimeSecs > 0.0 {
				stats.AverageDownloadRate = stats.TotalBytesDownloaded as f64
					/ stats.TotalDownloadTimeSecs
			}

			// Update peak rate
			let CurrentRate = if duration.as_secs_f64() > 0.0 {
				(bytes as f64 / duration.as_secs_f64()) as u64
			} else {
				0
			};

			if CurrentRate > stats.PeakDownloadRate {
				stats.PeakDownloadRate = CurrentRate;
			}
		} else {
			stats.FailedDownloads += 1;
		}

		stats.TotalDownloads += 1;

		stats.ActiveDownloads = stats.ActiveDownloads.saturating_sub(1);
	}

	/// Clone the tracked status for `DownloadID`, if present.
	pub async fn GetDownloadStatus(
		&self,

		DownloadID:&str,
	) -> Option<DownloadStatus> {
		self.ActiveDownloads.get_cloned(DownloadID)
	}

	/// Clone every tracked download status, ordered by id.
	pub async fn GetAllDownloads(&self) -> Vec<DownloadStatus> {
		self.ActiveDownloads
			.range_cloned::<String, _>(..)
			.map(|(_, Download)| Download)
			.collect()
	}

	/// Mark `DownloadID` `Cancelled`, remove its `.tmp` file when present,
	/// increment `CancelledDownloads` and decrement `ActiveDownloads`.
	///
	/// # Errors
	///
	/// Never returns `Err` today; the `Result` is kept for the call site.
	pub async fn CancelDownload(&self, DownloadID:&str) -> Result<()> {
		dev_log!(
			"update",
			"[DownloadManager] Cancelling download [ID: {}]",
			DownloadID
		);

		self.UpdateDownloadStatus(
			DownloadID,
			DownloadState::Cancelled,
			None,
			None,
		)
		.await?;

		// Clean up temporary file if it exists
		match self.GetDownloadStatus(DownloadID).await {
			Some(status) => {
				let TempPath = status.destination.with_extension("tmp");

				if TempPath.exists() {
					let _ = tokio::fs::remove_file(&TempPath).await;
				}
			},

			None => {},
		}

		// Update statistics
		{
			let mut stats = self.statistics.write().await;

			stats.CancelledDownloads += 1;

			stats.ActiveDownloads = stats.ActiveDownloads.saturating_sub(1);
		}

		Ok(())
	}

	/// Mark `DownloadID` `Paused`; the transfer loop then waits until it is
	/// resumed or cancelled.
	///
	/// # Errors
	///
	/// Never returns `Err` today; the `Result` is kept for the call site.
	pub async fn PauseDownload(&self, DownloadID:&str) -> Result<()> {
		self.UpdateDownloadStatus(
			DownloadID,
			DownloadState::Paused,
			None,
			None,
		)
		.await?;

		dev_log!(
			"update",
			"[DownloadManager] Download paused [ID: {}]",
			DownloadID
		);

		Ok(())
	}

	/// Set a `Paused` download to `Resuming` and then `Downloading`.
	///
	/// # Errors
	///
	/// Returns `AirError::Network` when `DownloadID` is unknown or not
	/// `Paused`.
	pub async fn ResumeDownload(&self, DownloadID:&str) -> Result<()> {
		match self.GetDownloadStatus(DownloadID).await {
			Some(status) => {
				if status.status == DownloadState::Paused {
					self.UpdateDownloadStatus(
						DownloadID,
						DownloadState::Resuming,
						None,
						None,
					)
					.await?;

					// The download loop handles the actual resume
					self.UpdateDownloadStatus(
						DownloadID,
						DownloadState::Downloading,
						None,
						None,
					)
					.await?;

					dev_log!(
						"update",
						"[DownloadManager] Download resumed [ID: {}]",
						DownloadID
					);
				} else {
					return Err(AirError::Network(
						"Can only resume paused downloads".to_string(),
					));
				}
			},

			None => {
				return Err(AirError::Network(
					"Download not found".to_string(),
				));
			},
		}

		Ok(())
	}

	/// Count tracked entries whose state is `Downloading`, `Verifying` or
	/// `Resuming`.
	pub async fn GetActiveDownloadCount(&self) -> usize {
		let mut Count = 0usize;

		let _ = self.ActiveDownloads.scan::<String, ()>(.., |_, s| {
			if matches!(
				s.status,
				DownloadState::Downloading
					| DownloadState::Verifying
					| DownloadState::Resuming
			) {
				Count += 1;
			}

			std::ops::ControlFlow::Continue(())
		});

		Count
	}

	/// Clone the aggregate statistics.
	pub async fn GetStatistics(&self) -> DownloadStatistics {
		self.statistics.read().await.clone()
	}

	/// Append a `QueuedDownload` with a fresh id, sort the queue by
	/// descending priority then ascending `AddedAt`, increment
	/// `QueuedDownloads` and return the id.
	///
	/// # Errors
	///
	/// Returns `AirError::Configuration` when a non-empty destination cannot
	/// be expanded.
	pub async fn QueueDownload(
		&self,

		url:String,

		destination:String,

		checksum:String,

		priority:DownloadPriority,
	) -> Result<String> {
		if !self.AppState.GetConfiguration().await.Downloader.Enabled {
			return Err(AirError::Configuration(
				"Downloader is disabled in the live configuration".to_string(),
			));
		}

		let DownloadID = Utility::GenerateRequestID();

		let destination = if destination.is_empty() {
			self.CurrentCacheDirectory()
				.await?
				.join(url.split('/').last().unwrap_or("download.bin"))
		} else {
			ConfigurationManager::Struct::ExpandPath(&destination)?
		};

		let queued_download = QueuedDownload {
			AddedAt:chrono::Utc::now(),

			DownloadID:DownloadID.clone(),

			MaxFileSize:None,

			ValidateDiskSpace:true,

			checksum,

			destination,

			priority,

			url,
		};

		let mut queue = self.DownloadQueue.write().await;

		queue.push_back(queued_download);

		// Sort by priority (higher priority first)
		queue.make_contiguous().sort_by(|a, b| {
			match b.priority.cmp(&a.priority) {
				std::cmp::Ordering::Equal => {
					// If same priority, use added_at (earlier first)
					a.AddedAt.cmp(&b.AddedAt)
				},
				order => order,
			}
		});

		{
			let mut stats = self.statistics.write().await;

			stats.QueuedDownloads += 1;
		}

		dev_log!(
			"update",
			"[DownloadManager] Download queued [ID: {}] with priority {:?}",
			DownloadID,
			priority
		);

		Ok(DownloadID)
	}

	/// Pop the front entry, decrement `QueuedDownloads` and spawn a task that
	/// runs `DownloadFileWithConfig` with the entry's URL, destination,
	/// checksum, priority and limits. Returns the queued id, or `None` when
	/// the queue is empty.
	///
	/// # Errors
	///
	/// Never returns `Err` today; the `Result` is kept for the call site.
	pub async fn ProcessQueue(&self) -> Result<Option<String>> {
		if !self.AppState.GetConfiguration().await.Downloader.Enabled {
			return Ok(None);
		}

		let mut queue = self.DownloadQueue.write().await;

		match queue.pop_front() {
			Some(queued) => {
				let download_id = queued.DownloadID.clone();

				drop(queue); // Release lock before starting download

				let Live = self
					.AppState
					.GetConfiguration()
					.await
					.Downloader
					.clone();

				let config = DownloadConfig {
					MaxFileSize:queued.MaxFileSize,

					MaxRetries:Live.MaxRetries,

					ValidateDiskSpace:queued.ValidateDiskSpace,

					checksum:queued.checksum.clone(),

					destination:A!(queued.destination |> Lossy),

					priority:queued.priority,

					url:queued.url.clone(),

					TimeoutSecs:Live.DownloadTimeoutSecs,

					..Default::default()
				};

				{
					let mut stats = self.statistics.write().await;

					stats.QueuedDownloads =
						stats.QueuedDownloads.saturating_sub(1);
				}

				// Spawn download task in background
				let manager = self.clone();

				let download_id_clone = download_id.clone();

				tokio::spawn(async move {
					match manager.DownloadFileWithConfig(config).await {
						Err(e) => {
							dev_log!(
								"update",
								"error: [DownloadManager] Queued download \
								 failed [ID: {}]: {}",
								download_id_clone,
								e
							); // Update download status to failed

							let _ = manager
								.UpdateDownloadStatus(
									&download_id_clone,
									DownloadState::Failed,
									None,
									Some(e.to_string()),
								)
								.await;
						},

						Ok(_) => {},
					}
				});

				Ok(Some(download_id))
			},

			None => Ok(None),
		}
	}

	/// Spawn `BackgroundTaskLoop` and return its handle.
	///
	/// # Errors
	///
	/// Never returns `Err` today; the `Result` is kept for the call site.
	pub async fn StartBackgroundTasks(
		&self,
	) -> Result<tokio::task::JoinHandle<()>> {
		let manager = self.clone();

		let handle = tokio::spawn(async move {
			manager.BackgroundTaskLoop().await;
		});

		*self.BackgroundTask.write().await = Some(handle.abort_handle());

		dev_log!("update", "[DownloadManager] Background tasks started");

		Ok(handle)
	}

	/// Every 60 s: process one queued download, remove finished entries from
	/// tracking and delete cache files older than seven days.
	async fn BackgroundTaskLoop(&self) {
		let mut interval = tokio::time::interval(Duration::from_secs(60));

		loop {
			interval.tick().await;

			// Process queue
			match self.ProcessQueue().await {
				Err(e) => {
					dev_log!(
						"update",
						"error: [DownloadManager] Queue processing error: {}",
						e
					);
				},

				Ok(_) => {},
			}

			// Clean up completed downloads
			self.CleanupCompletedDownloads().await;

			// Clean up old cache files
			match self.CleanupCache().await {
				Err(e) => {
					dev_log!(
						"update",
						"error: [DownloadManager] Cache cleanup failed: {}",
						e
					);
				},

				Ok(_) => {},
			}
		}
	}

	/// Remove entries whose state is `Completed`, `Failed` or `Cancelled`
	/// from the tracking map.
	async fn CleanupCompletedDownloads(&self) {
		let mut Stale:Vec<String> = Vec::new();

		let _ = self.ActiveDownloads.scan::<String, ()>(.., |Key, download| {
			if matches!(
				download.status,
				DownloadState::Completed
					| DownloadState::Failed
					| DownloadState::Cancelled
			) {
				Stale.push(Key.clone());
			}

			std::ops::ControlFlow::Continue(())
		});

		let cleaned_count = Stale.len();

		for Key in Stale {
			self.ActiveDownloads.remove(&Key);
		}

		if cleaned_count > 0 {
			dev_log!(
				"update",
				"[DownloadManager] Cleaned up {} completed downloads",
				cleaned_count
			);
		}
	}

	/// Delete files in the cache directory older than seven days, skipping
	/// any path that is the destination of a tracked download.
	///
	/// # Errors
	///
	/// Returns `AirError::FileSystem` when the directory or an entry cannot
	/// be read or its metadata or modification time is unavailable; a failed
	/// removal is logged.
	async fn CleanupCache(&self) -> Result<()> {
		let now = chrono::Utc::now();

		let CacheDirectory = self.CurrentCacheDirectory().await?;

		let mut entries =
			tokio::fs::read_dir(&CacheDirectory).await.map_err(|e| {
				AirError::FileSystem(format!(
					"Failed to read cache directory: {}",
					e
				))
			})?;

		let mut cleaned_count = 0;

		while let Some(entry) = entries.next_entry().await.map_err(|e| {
			AirError::FileSystem(format!("Failed to read cache entry: {}", e))
		})? {
			let metadata = entry.metadata().await.map_err(|e| {
				AirError::FileSystem(format!(
					"Failed to get file metadata: {}",
					e
				))
			})?;

			if metadata.is_file() {
				let path = entry.path();

				// Skip if file is being actively used (check for active
				// downloads)
				let IsActive = {
					let mut Active = false;

					let _ =
						self.ActiveDownloads.scan::<String, ()>(.., |_, d| {
							if d.destination == path {
								Active = true;

								std::ops::ControlFlow::Break(())
							} else {
								std::ops::ControlFlow::Continue(())
							}
						});

					Active
				};

				if IsActive {
					continue;
				}

				let age = now.signed_duration_since(chrono::DateTime::<
					chrono::Utc,
				>::from(
					metadata.modified().map_err(|e| {
						AirError::FileSystem(format!(
							"Failed to get modification time: {}",
							e
						))
					})?,
				));

				if age.num_days() > 7 {
					match tokio::fs::remove_file(&path).await {
						Ok(_) => {
							dev_log!(
								"update",
								"[DownloadManager] Removed old cache file: {}",
								entry.file_name().to_string_lossy()
							);

							cleaned_count += 1;
						},

						Err(e) => {
							dev_log!(
								"update",
								"warn: [DownloadManager] Failed to remove \
								 cache file {}: {}",
								entry.file_name().to_string_lossy(),
								e
							);
						},
					}
				}
			}
		}

		if cleaned_count > 0 {
			dev_log!(
				"update",
				"[DownloadManager] Cleaned up {} old cache files",
				cleaned_count
			);
		}

		Ok(())
	}

	/// Cancel every `Downloading` download, abort the background loop started
	/// by `StartBackgroundTasks` and mark the `downloader` service `Stopped`.
	pub async fn StopBackgroundTasks(&self) {
		dev_log!("update", "[DownloadManager] Stopping background tasks");

		if let Some(Handle) = self.BackgroundTask.write().await.take() {
			Handle.abort();

			dev_log!("update", "[DownloadManager] Background loop aborted");
		}

		// Cancel all active downloads - collect IDs first
		let ids_to_cancel:Vec<String> = {
			let mut IDs = Vec::new();

			let _ = self.ActiveDownloads.scan::<String, ()>(.., |id, s| {
				if matches!(s.status, DownloadState::Downloading) {
					IDs.push(id.clone());
				}

				std::ops::ControlFlow::Continue(())
			});

			IDs
		};

		// Now cancel downloads without holding the read lock
		for id in ids_to_cancel {
			let _ = self.CancelDownload(&id).await;
		}

		// Stop service status
		let _ = self
			.AppState
			.UpdateServiceStatus(
				"downloader",
				crate::ApplicationState::ServiceStatus::Enum::Stopped,
			)
			.await;
	}

	/// Set the global bandwidth limit to `mb_per_sec` clamped to
	/// `[1, 1000]`: the token bucket rate becomes that many bytes per second
	/// with a 5x burst, and `BandwidthLimiter` is replaced with one permit
	/// per MB/s. The log reports the unclamped value.
	pub async fn SetBandwidthLimit(&mut self, mb_per_sec:usize) {
		let bytes_per_sec = (mb_per_sec.max(1).min(1000) * 1024 * 1024) as u64;

		// Update token bucket refill rate
		{
			let mut bucket = self.TokenBucket.write().await;

			bucket.SetRate(bytes_per_sec);
		}

		// Also update semaphore for global limit (1 permit = 1MB)
		let permits = mb_per_sec.max(1).min(1000);

		self.BandwidthLimiter = Arc::new(Semaphore::new(permits));

		dev_log!(
			"update",
			"[DownloadManager] Bandwidth limit set to {} MB/s ({} bytes/s)",
			mb_per_sec,
			bytes_per_sec
		);
	}

	/// Replace `ConcurrentLimiter` with `max` permits clamped to `[1, 20]`.
	/// The log reports the unclamped value.
	pub async fn SetMaxConcurrentDownloads(&mut self, max:usize) {
		self.ConcurrentLimiter = Arc::new(Semaphore::new(max.max(1).min(20)));

		dev_log!(
			"update",
			"[DownloadManager] Max concurrent downloads set to {}",
			max
		);
	}
}

impl Clone for Struct {
	fn clone(&self) -> Self {
		Self {
			ActiveDownloads:self.ActiveDownloads.clone(),

			AppState:self.AppState.clone(),

			BackgroundTask:self.BackgroundTask.clone(),

			BandwidthLimiter:self.BandwidthLimiter.clone(),

			CacheDirectory:self.CacheDirectory.clone(),

			ChecksumVerifier:self.ChecksumVerifier.clone(),

			ConcurrentLimiter:self.ConcurrentLimiter.clone(),

			DownloadQueue:self.DownloadQueue.clone(),

			TokenBucket:self.TokenBucket.clone(),

			client:self.client.clone(),

			ClientTimeoutSecs:self.ClientTimeoutSecs.clone(),

			statistics:self.statistics.clone(),
		}
	}
}

impl Default for DownloadStatistics {
	fn default() -> Self {
		Self {
			ActiveDownloads:0,

			AverageDownloadRate:0.0,

			CancelledDownloads:0,

			FailedDownloads:0,

			PeakDownloadRate:0,

			QueuedDownloads:0,

			SuccessfulDownloads:0,

			TotalBytesDownloaded:0,

			TotalDownloadTimeSecs:0.0,

			TotalDownloads:0,
		}
	}
}

/// Helper to extract the expected checksum from a download configuration.
fn ExpectedChecksumFromConfig(config:&DownloadConfig) -> Option<&str> {
	if config.checksum.is_empty() { None } else { Some(&config.checksum) }
}

/// Byte range and temp-file location for one chunk of a chunked download.
#[derive(Debug, Clone)]
struct ChunkInfo {
	/// First byte of the range, inclusive.
	start:u64,

	/// Last byte of the range, inclusive.
	end:u64,

	/// Bytes downloaded into `temp_path` so far; always 0 in the current
	/// implementation.
	downloaded:u64,

	/// File holding this chunk's bytes.
	temp_path:PathBuf,
}

/// Chunked download result; currently unused.
#[derive(Debug)]
struct ParallelDownloadResult {
	/// Chunks that were downloaded.
	chunks:Vec<ChunkInfo>,

	/// Total size of the reassembled file.
	total_size:u64,
}

/// Second `impl Struct` block: chunked parallel download and its helpers.
impl Struct {
	/// Download a large file in parallel ranges: `ValidateAndSanitizeURL`,
	/// a HEAD request for the size, a fall back to `DownloadFile` below
	/// 50 MiB, up to four concurrent `Range` fetches into a
	/// `<destination>.chunks` directory, reassembly sorted by start byte,
	/// removal of the chunk directory and checksum verification when
	/// `checksum` is non-empty.
	///
	/// # Errors
	///
	/// Returns `AirError::Network` for an invalid URL, a failed HEAD request
	/// or missing `Content-Length`, a non-206 chunk response or a checksum
	/// mismatch; `AirError::Validation` when `chunk_size_mb` is 0;
	/// `FileSystem` when the chunk directory, a chunk file, the destination or
	/// the reassembly fails.
	pub async fn DownloadFileWithChunks(
		&self,

		url:String,

		destination:String,

		checksum:String,

		chunk_size_mb:usize,
	) -> Result<DownloadResult> {
		dev_log!(
			"update",
			"[DownloadManager] Starting chunked download - URL: {}, Chunk \
			 size: {} MB",
			url,
			chunk_size_mb
		);

		// Defensive: Validate URL first
		let sanitized_url = Self::ValidateAndSanitizeURL(&url)?;

		// Refuse a zero chunk size instead of dividing by zero below.
		if chunk_size_mb == 0 {
			return Err(AirError::Validation(
				"chunk_size_mb must be greater than 0".to_string(),
			));
		}

		// Get file size first using HEAD request
		let total_size = self.GetRemoteFileSize(&sanitized_url).await?;

		dev_log!(
			"update",
			"[DownloadManager] Remote file size: {} bytes",
			total_size
		);

		// For small files, use normal download
		// 50MB

		if total_size < (50 * 1024 * 1024) {
			dev_log!(
				"update",
				"[DownloadManager] File too small for chunked download, using \
				 normal download"
			);

			return self.DownloadFile(url, destination, checksum).await;
		}

		// Calculate number of chunks
		let chunk_size = (chunk_size_mb * 1024 * 1024) as u64;

		let num_chunks = ((total_size + chunk_size - 1) / chunk_size) as usize;

		// Max 4 concurrent chunks
		let num_concurrent = num_chunks.min(4);

		dev_log!(
			"update",
			"[DownloadManager] Downloading in {} chunks ({} concurrent)",
			num_chunks,
			num_concurrent
		);

		let DownloadID = Utility::GenerateRequestID();

		let DestinationPath = if destination.is_empty() {
			self.CurrentCacheDirectory()
				.await?
				.join(sanitized_url.split('/').last().unwrap_or("download.bin"))
		} else {
			ConfigurationManager::Struct::ExpandPath(&destination)?
		};

		// Create temporary directory for chunks
		let temp_dir = DestinationPath.with_extension("chunks");

		tokio::fs::create_dir_all(&temp_dir).await.map_err(|e| {
			AirError::FileSystem(format!(
				"Failed to create temp directory: {}",
				e
			))
		})?;

		// Initialize chunk tracking
		let mut chunks = Vec::with_capacity(num_chunks);

		for i in 0..num_chunks {
			let start = (i as u64) * chunk_size;

			let end = std::cmp::min(start + chunk_size - 1, total_size - 1);

			chunks.push(ChunkInfo {
				downloaded:0,
				end,
				start,
				temp_path:temp_dir.join(format!("chunk_{:04}", i)),
			});
		}

		// Track overall progress
		let downloaded_tracker = Arc::new(RwLock::new(0u64));

		let completed_tracker = Arc::new(RwLock::new(0usize));

		// Download chunks in parallel
		let mut handles = Vec::new();

		for (i, chunk) in chunks.iter().enumerate() {
			let manager = self.clone();

			let url_clone = sanitized_url.clone();

			let chunk_clone = chunk.clone();

			let downloaded_tracker = downloaded_tracker.clone();

			let completed_tracker = completed_tracker.clone();

			let handle = tokio::spawn(async move {
				manager.DownloadChunk(&url_clone, &chunk_clone, i).await?;

				// Update progress
				{
					let mut downloaded = downloaded_tracker.write().await;

					let mut completed = completed_tracker.write().await;

					*downloaded += chunk_clone.end - chunk_clone.start + 1;
					*completed += 1;

					dev_log!(
						"update",
						"Chunk {} completed ({}/{}) - Progress: {:.1}%",
						i + 1,
						*completed,
						num_chunks,
						(*downloaded as f32 / total_size as f32) * 100.0
					);
				}

				Ok::<_, AirError>(())
			});

			// Limit concurrency
			if (i + 1) % num_concurrent == 0 {
				for handle in handles.drain(..) {
					handle.await??;
				}
			}

			handles.push(handle);
		}

		// Wait for remaining chunks
		for handle in handles {
			handle.await??;
		}

		// Reassemble chunks
		dev_log!(
			"update",
			"[DownloadManager] Reassembling chunks into final file"
		);

		self.ReassembleChunks(&chunks, &DestinationPath).await?;

		// Clean up temporary directory
		tokio::fs::remove_dir_all(&temp_dir).await.map_err(|e| {
			dev_log!(
				"update",
				"warn: [DownloadManager] Failed to clean up temp directory: {}",
				e
			);

			AirError::FileSystem(e.to_string())
		})?;

		// Verify checksum
		if !checksum.is_empty() {
			self.VerifyChecksum(&DestinationPath, &checksum).await?;
		}

		dev_log!(
			"update",
			"[DownloadManager] Chunked download completed successfully"
		);

		Ok(DownloadResult {
			AverageRate:0,
			checksum:self.CalculateChecksum(&DestinationPath).await?,
			duration:Duration::from_secs(0),
			path:A!(DestinationPath |> Lossy),
			size:total_size,
		})
	}

	/// Issue a HEAD request for `url` (30 s timeout) and return the
	/// `Content-Length`.
	///
	/// # Errors
	///
	/// Returns `AirError::Network` when the request fails, the status is not
	/// successful, or `Content-Length` is absent.
	async fn GetRemoteFileSize(&self, url:&str) -> Result<u64> {
		let Client = self.CurrentClient().await?;

		let response = Client
			.head(url)
			.timeout(Duration::from_secs(30))
			.send()
			.await
			.map_err(|e| {
				AirError::Network(format!("Failed to get file size: {}", e))
			})?;

		A!(Guard(
			response.status().is_success(),
			AirError::Network(format!(
				"Failed to get file size: {}",
				response.status()
			))
		));

		response.content_length().ok_or_else(|| {
			AirError::Network("Content-Length header not found".to_string())
		})
	}

	/// Fetch `chunk.start..=chunk.end` with a `Range` header (300 s timeout),
	/// require `206 Partial Content`, and write the bytes to
	/// `chunk.temp_path`.
	///
	/// # Errors
	///
	/// Returns `AirError::Network` when the request fails, the status is not
	/// `206` or the body cannot be read, and `FileSystem` when the chunk file
	/// cannot be written.
	async fn DownloadChunk(
		&self,

		url:&str,

		chunk:&ChunkInfo,

		chunk_index:usize,
	) -> Result<()> {
		dev_log!(
			"update",
			"[DownloadManager] Downloading chunk {} (bytes {}-{})",
			chunk_index,
			chunk.start,
			chunk.end
		);

		let Client = self.CurrentClient().await?;

		let response = Client
			.get(url)
			.header(
				reqwest::header::RANGE,
				format!("bytes={}-{}", chunk.start, chunk.end),
			)
			.timeout(Duration::from_secs(300))
			.send()
			.await
			.map_err(|e| {
				AirError::Network(format!(
					"Failed to start chunk download: {}",
					e
				))
			})?;

		if response.status() != reqwest::StatusCode::PARTIAL_CONTENT {
			return Err(AirError::Network(format!(
				"Chunk download failed with status: {}",
				response.status()
			)));
		}

		// Save chunk to temporary file
		let bytes = response.bytes().await.map_err(|e| {
			AirError::Network(format!("Failed to read chunk bytes: {}", e))
		})?;

		tokio::fs::write(&chunk.temp_path, &bytes).await.map_err(|e| {
			AirError::FileSystem(format!("Failed to write chunk: {}", e))
		})?;

		dev_log!(
			"update",
			"[DownloadManager] Chunk {} downloaded: {} bytes",
			chunk_index,
			bytes.len()
		);

		Ok(())
	}

	/// Create `destination`, append each chunk's file in ascending `start`
	/// order and flush.
	///
	/// # Errors
	///
	/// Returns `AirError::FileSystem` when the destination cannot be created,
	/// a chunk file cannot be read, or a write or flush fails.
	async fn ReassembleChunks(
		&self,

		chunks:&[ChunkInfo],

		destination:&Path,
	) -> Result<()> {
		use tokio::io::AsyncWriteExt;

		let mut file =
			tokio::fs::File::create(destination).await.map_err(|e| {
				AirError::FileSystem(format!(
					"Failed to create destination file: {}",
					e
				))
			})?;

		// Sort chunks by start position
		let mut sorted_chunks:Vec<_> = chunks.iter().collect();

		sorted_chunks.sort_by_key(|c| c.start);

		for chunk in sorted_chunks {
			file.write_all(&tokio::fs::read(&chunk.temp_path).await.map_err(
				|e| {
					AirError::FileSystem(format!("Failed to read chunk: {}", e))
				},
			)?)
			.await
			.map_err(|e| {
				AirError::FileSystem(format!(
					"Failed to write chunk to file: {}",
					e
				))
			})?;

			dev_log!(
				"update",
				"[DownloadManager] Reassembled chunk (bytes {}-{})",
				chunk.start,
				chunk.end
			);
		}

		file.flush().await.map_err(|e| {
			AirError::FileSystem(format!("Failed to flush file: {}", e))
		})?;

		dev_log!(
			"update",
			"[DownloadManager] All chunks reassembled successfully"
		);

		Ok(())
	}
}
