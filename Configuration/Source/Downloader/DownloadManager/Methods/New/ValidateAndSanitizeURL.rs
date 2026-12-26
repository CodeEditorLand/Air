impl Struct {

	/// Trim `url`, reject it when empty, unparseable, not `http`/`https` or
	/// without a host, drop any password, and return the string form.
	///
	/// In release builds only, `localhost`, `127.0.0.1`, `::1`, `192.168.*`,
	/// `10.*` and `172.16.*` hosts are refused.
	///
	/// # Errors
	///
	/// Returns `AirError::Network` for each rejected form.
	pub fn ValidateAndSanitizeURL(url:&str) -> Result<String> {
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
}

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
	Downloader::{
		DownloadManager::Struct,
		RateLimit::Struct as TokenBucket,
		Type::{
			DownloadConfig::Struct as DownloadConfig,
			DownloadPriority::Enum as DownloadPriority,
			DownloadResult::Struct as DownloadResult,
			DownloadState::Enum as DownloadState,
			DownloadStatistics::Struct as DownloadStatistics,
			DownloadStatus::Struct as DownloadStatus,
			ProgressCallback::Type as ProgressCallback,
			QueuedDownload::Struct as QueuedDownload,
		},
	},
	Result,
	Utility,
	dev_log,
};
