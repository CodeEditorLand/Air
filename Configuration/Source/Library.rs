//! # LibraryAir::Library: background daemon for Land
//!
//! ## Contract
//!
//! - Module tree: declares `Template` (`macro_use`), `Assembly`,
//!   `ApplicationState`, `Authentication`, `CLI`, `Client`, `Configuration`,
//!   `Daemon`, `DevLog`, `Downloader`, `HealthCheck`, `HTTP`, `Indexing`,
//!   `Logging`, `Metrics`, `Resilience`, `Security`, `Tracing`, `Plugins`,
//!   `Updates` and `Vine`; the Vine gRPC server listens on the configured
//!   `gRPC.BindAddress` (default `[::1]:50053`; Cocoon uses 50052).
//! - `Version`, `DefaultConfigFile` (`Air.toml`), `DefaultBindAddress`
//!   (`[::1]:50053`) and `ProtocolVersion` (`1`): build and protocol constants.
//! - `AirError`: the crate error enum with `thiserror` messages and `From`
//!   conversions from `reqwest::Error`, `std::io::Error`,
//!   `tonic::transport::Error`, `serde_json::Error`, `toml::de::Error`,
//!   `uuid::Error`, `tokio::task::JoinError`, `&str`, `String` and
//!   `(HealthStatus, Option<String>)`.
//! - `Result<T>`: alias for `std::result::Result<T, AirError>`.
//! - `Utility`: ID, timestamp, path, URL, string and port validation, log
//!   sanitisation, backoff, byte formatting and duration parsing helpers.
//!
//! ## Limits
//!
//! - `Utility::ValidateFilePath` rejects empty paths, paths over 4096 bytes,
//!   `..`, NUL and (on non-Windows) backslashes; it does not canonicalise or
//!   touch the filesystem.
//! - `Utility::ValidateURL` checks only emptiness, 2048-byte length, the `http://`
//!   or `https://` prefix and NUL, not full RFC 3986 syntax.
//! - `Utility::SanitizeForLogging` does not redact secrets; it truncates by
//!   bytes and replaces newlines, carriage returns and tabs, and panics when
//!   `MaxLength` is not a UTF-8 char boundary.
//! - `Utility::CalculateBackoffDelay` applies ±25% jitter after capping, so the
//!   result can exceed `MaxDelayMs` by up to 25%. The doubling itself is
//!   `Hosted::Backoff::Millis`, which saturates at `MaxDelayMs` for a large
//!   `Attempt` instead of overflowing.
//! - `Utility::ParseDurationToMillis` reports malformed input as
//!   `AirError::Internal`, not `Validation`.
//!
//! Crate root: this file declares the module tree and owns `Version`,
//! `DefaultConfigFile`, `DefaultBindAddress`, `ProtocolVersion`, `AirError`,
//! `Result` and the inline `Utility` module.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables,
	unused_assignments,
	unused_mut,
	clippy::single_match,
	clippy::collapsible_match,
	clippy::match_like_matches_macro,
	clippy::needless_match,
	clippy::question_mark,
	clippy::tabs_in_doc_comments,
	clippy::unnecessary_lazy_evaluations
)]

#[macro_use]
pub mod Template;

pub mod Assembly;

/// The product-plane boundary gate.
pub mod Boundary;

pub mod ApplicationState;

pub mod Authentication;

pub mod CLI;

pub mod Client;

pub mod Configuration;
pub use Configuration::ConfigurationConfigurationManager;
pub use Configuration::ConfigurationManager;

pub mod Daemon;

pub mod DevLog;

pub mod Downloader;

pub mod HealthCheck;

pub mod HTTP;

pub mod Indexing;

pub mod Logging;

pub mod Metrics;

pub mod Resilience;

pub mod Security;

pub mod Tracing;

pub mod Plugins;

pub mod Updates;

pub mod Vine;

/// Generated upstream extension media types (`Configuration/Generated/ContributionLanguage.rs`,
/// written by Maintain LanguageAssociations).
#[path = "../Generated/ContributionLanguage.rs"]
pub mod Generated_ContributionLanguage;

/// The crate version from `CARGO_PKG_VERSION`.
pub const Version: &str = env!("CARGO_PKG_VERSION");

/// Default configuration file name, used for the default path
/// `<config_dir>/Air/Air.toml` when no `--config` path is given.
pub const DefaultConfigFile: &str = "Air.toml";

/// Default gRPC bind address for the Vine server, projected from the generated
/// endpoint table (`Common::Generated::Endpoint::AirgRPC_DefaultAddress`).
pub const DefaultBindAddress: &str =
	Common::Generated::Endpoint::AirgRPC_DefaultAddress;

/// Protocol version for Mountain-Air communication: sent in gRPC messages
/// and checked by clients; version 1 is the initial Vine protocol.
pub const ProtocolVersion: u32 = 1;

/// Error type for Air operations, with one message string per failure kind.
#[derive(Debug, thiserror::Error, Clone)]
pub enum AirError {
	/// Configuration loading or validation failure.
	#[error("Configuration error: {0}")]
	Configuration(String),

	/// Authentication failure.
	#[error("Authentication error: {0}")]
	Authentication(String),

	/// Network request failure.
	#[error("Network error: {0}")]
	Network(String),

	/// File system operation failure.
	#[error("File system error: {0}")]
	FileSystem(String),

	/// gRPC transport or call failure.
	#[error("gRPC error: {0}")]
	gRPC(String),

	/// Serialization or parsing failure.
	#[error("Serialization error: {0}")]
	Serialization(String),

	/// Internal invariant or task failure.
	#[error("Internal error: {0}")]
	Internal(String),

	/// A configured resource limit was exceeded.
	#[error("Resource limit exceeded: {0}")]
	ResourceLimit(String),

	/// A required service is unavailable.
	#[error("Service unavailable: {0}")]
	ServiceUnavailable(String),

	/// Input validation failure.
	#[error("Validation error: {0}")]
	Validation(String),

	/// Operation timed out.
	#[error("Timeout error: {0}")]
	Timeout(String),

	/// Plugin load or execution failure.
	#[error("Plugin error: {0}")]
	Plugin(String),

	/// Hot-reload failure.
	#[error("Hot-reload error: {0}")]
	HotReload(String),

	/// Connection failure.
	#[error("Connection error: {0}")]
	Connection(String),

	/// Rate limit exceeded.
	#[error("Rate limit exceeded: {0}")]
	RateLimit(String),

	/// Circuit breaker is open.
	#[error("Circuit breaker open: {0}")]
	CircuitBreaker(String),
}

impl From<reqwest::Error> for AirError {
	fn from(err: reqwest::Error) -> Self { AirError::Network(err.to_string()) }
}

impl From<std::io::Error> for AirError {
	fn from(err: std::io::Error) -> Self {
		AirError::FileSystem(err.to_string())
	}
}

impl From<tonic::transport::Error> for AirError {
	fn from(err: tonic::transport::Error) -> Self {
		AirError::gRPC(err.to_string())
	}
}

impl From<serde_json::Error> for AirError {
	fn from(err: serde_json::Error) -> Self {
		AirError::Serialization(err.to_string())
	}
}

impl From<toml::de::Error> for AirError {
	fn from(err: toml::de::Error) -> Self {
		AirError::Serialization(err.to_string())
	}
}

impl From<uuid::Error> for AirError {
	fn from(err: uuid::Error) -> Self {
		AirError::Internal(format!("UUID error: {}", err))
	}
}

impl From<tokio::task::JoinError> for AirError {
	fn from(err: tokio::task::JoinError) -> Self {
		AirError::Internal(format!("Task join error: {}", err))
	}
}

impl From<&str> for AirError {
	fn from(err: &str) -> Self { AirError::Internal(err.to_string()) }
}

impl From<String> for AirError {
	fn from(err: String) -> Self { AirError::Internal(err) }
}

impl
	From<(
		crate::HealthCheck::Contract::HealthStatus::ContractHealthStatus,
		Option<String>,
	)> for AirError
{
	fn from(
		(status, message): (
			crate::HealthCheck::Contract::HealthStatus::ContractHealthStatus,
			Option<String>,
		),
	) -> Self {
		AirError::ServiceUnavailable(
			message.unwrap_or_else(|| {
				format!("Health check failed: {:?}", status)
			}),
		)
	}
}

/// Convenience alias for `std::result::Result<T, AirError>`.
pub type Result<T> = std::result::Result<T, AirError>;

/// Defensive helpers for IDs, timestamps, validation, log sanitisation,
/// backoff, byte formatting and duration parsing.
pub mod Utility {
	/// Generate a UUID v4 string for tracing and correlation.
	pub fn GenerateRequestID() -> String { Hosted::Identity::UUID::Mint() }

	/// Generate `{Prefix}-{uuid}`.
	///
	/// # Examples
	///
	/// ```
	/// # use LibraryAir::Utility::GenerateRequestIDWithPrefix;
	/// let id = GenerateRequestIDWithPrefix("auth");
	/// assert!(id.starts_with("auth-"));
	/// ```
	pub fn GenerateRequestIDWithPrefix(Prefix: &str) -> String {
		format!("{}-{}", Prefix, Hosted::Identity::UUID::Mint())
	}

	/// Return milliseconds since the UNIX epoch, or 0 when the system time is
	/// unavailable or before the epoch. Delegates to
	/// `Hosted::Time::Now_Millis`.
	pub fn CurrentTimestamp() -> u64 { Hosted::Time::Now_Millis::Fn() }

	/// Return seconds since the UNIX epoch, or 0 when the system time is
	/// unavailable or before the epoch. Delegates to
	/// `Hosted::Time::Now_Seconds`.
	pub fn CurrentTimestampSeconds() -> u64 { Hosted::Time::Now_Seconds::Fn() }

	/// Convert milliseconds since the UNIX epoch to an RFC 3339 string, or
	/// `Invalid timestamp` when the value cannot be represented.
	pub fn TimestampToISO8601(Millis: u64) -> String {
		match std::time::UNIX_EPOCH
			.checked_add(std::time::Duration::from_millis(Millis))
		{
			Some(Time) => {
				use std::time::SystemTime;

				match SystemTime::try_from(Time) {
					Ok(SystemTime) => {
						let DateTime: chrono::DateTime<chrono::Utc> =
							SystemTime.into();

						DateTime.to_rfc3339()
					},

					Err(_) => "Invalid timestamp".to_string(),
				}
			},

			None => "Invalid timestamp".to_string(),
		}
	}

	/// Reject an empty path, a path over 4096 bytes, a path containing `..`
	/// or NUL, and (on non-Windows) a path containing a backslash.
	///
	/// # Errors
	///
	/// Returns `AirError::Validation` for the first failing check.
	pub fn ValidateFilePath(Path: &str) -> Result<()> {
		// Null check
		if Path.is_empty() {
			return Err(AirError::Validation("Path is empty".to_string()));
		}

		// Length check
		if Path.len() > 4096 {
			return Err(AirError::Validation(
				"Path too long (max: 4096 characters)".to_string(),
			));
		}

		// Path traversal check
		if Path.contains("..") {
			return Err(AirError::Validation(
				"Path contains '..' (potential path traversal)".to_string(),
			));
		}

		// Platform-specific checks
		if Hosted::Platform::Is_Windows::Const {

			// Additional Windows-specific checks could be added here
		} else if Path.contains('\\') {
			// On Unix, backslashes are unusual
			return Err(AirError::Validation(
				"Path contains backslash on Unix".to_string(),
			));
		}

		// Null character check
		if Path.contains('\0') {
			return Err(AirError::Validation(
				"Path contains null character".to_string(),
			));
		}

		Ok(())
	}

	/// Reject an empty URL, one over 2048 bytes, one not starting with
	/// `http://` or `https://`, and one containing NUL.
	///
	/// # Errors
	///
	/// Returns `AirError::Validation` for the first failing check.
	pub fn ValidateURL(URL: &str) -> Result<()> {
		// Null check
		if URL.is_empty() {
			return Err(AirError::Validation("URL is empty".to_string()));
		}

		// Length check
		if URL.len() > 2048 {
			return Err(AirError::Validation(
				"URL too long (max: 2048 characters)".to_string(),
			));
		}

		// Basic scheme check
		A!(Guard(
			URL.starts_with("http://") || URL.starts_with("https://"),
			AirError::Validation(
				"URL must start with http:// or https://".to_string()
			)
		));

		// Null character check
		if URL.contains('\0') {
			return Err(AirError::Validation(
				"URL contains null character".to_string(),
			));
		}

		// FUTURE: More comprehensive validation using url crate for full RFC
		// 3986 compliance
		Ok(())
	}

	/// Require `Value.len()` to be within `MinLen..=MaxLen` bytes.
	///
	/// # Errors
	///
	/// Returns `AirError::Validation` when the byte length is outside the
	/// bounds.
	pub fn ValidateStringLength(
		Value: &str,

		MinLen: usize,

		MaxLen: usize,
	) -> Result<()> {
		if Value.len() < MinLen {
			return Err(AirError::Validation(format!(
				"String too short (min: {}, got: {})",
				MinLen,
				Value.len()
			)));
		}

		if Value.len() > MaxLen {
			return Err(AirError::Validation(format!(
				"String too long (max: {}, got: {})",
				MaxLen,
				Value.len()
			)));
		}

		Ok(())
	}

	/// Reject port 0; every other `u16` value is accepted.
	///
	/// # Errors
	///
	/// Returns `AirError::Validation` when `Port` is 0.
	pub fn ValidatePort(Port: u16) -> Result<()> {
		if Port == 0 {
			return Err(AirError::Validation("Port cannot be 0".to_string()));
		}

		// Port 0 is valid for binding (ephemeral), but not for configuration
		// Port 1024 and below require root/admin privileges
		// We allow any port 1-65535 for flexibility
		Ok(())
	}

	/// Truncate to `MaxLength` bytes, replace newlines, carriage returns and
	/// tabs with spaces, and append `[...]` when truncated.
	///
	/// # Panics
	///
	/// Panics when `MaxLength` is not a UTF-8 character boundary of `Value`.
	pub fn SanitizeForLogging(Value: &str, MaxLength: usize) -> String {
		// Truncate if too long
		let Truncated =
			if Value.len() > MaxLength { &Value[..MaxLength] } else { Value };

		// Remove or escape sensitive patterns
		let Sanitized = Truncated
			.replace('\n', " ")
			.replace('\r', " ")
			.replace(char::from(9), " ");

		// If we truncated, add indicator
		if Value.len() > MaxLength {
			format!("{}[...]", Sanitized)
		} else {
			Sanitized.to_string()
		}
	}

	/// Return `BaseDelayMs * 2^Attempt` capped at `MaxDelayMs`, then jittered
	/// by up to ±25% (at least 1 ms), clamped at 0.
	///
	/// The doubling and its saturation are owned by `Hosted::Backoff::Millis`,
	/// so a large `Attempt` saturates at `MaxDelayMs` instead of overflowing.
	pub fn CalculateBackoffDelay(
		Attempt: u32,

		BaseDelayMs: u64,

		MaxDelayMs: u64,
	) -> u64 {
		// Shared bounded doubling: base * 2^attempt, capped and saturating.
		let CappedDelay =
			Hosted::Backoff::Millis::Fn(Attempt, BaseDelayMs, MaxDelayMs);

		let Seed = (Hosted::Time::Now_Nanos::Fn() % 1_000_000_000) as u64;

		// 25% of delay, at least 1ms
		let JitterRange = (CappedDelay / 4).max(1);

		// Apply jitter (ensure non-negative)
		((CappedDelay as i64)
			+ ((Seed % (2 * JitterRange)) as i64 - JitterRange as i64))
			.max(0) as u64
	}

	/// Format `Bytes` with binary units: `B`, or two-decimal `KB`, `MB`, `GB`
	/// or `TB`.
	pub fn FormatBytes(Bytes: u64) -> String {
		const KB: u64 = 1024;

		const MB: u64 = KB * 1024;

		const GB: u64 = MB * 1024;

		const TB: u64 = GB * 1024;

		if Bytes >= TB {
			format!("{:.2} TB", Bytes as f64 / TB as f64)
		} else if Bytes >= GB {
			format!("{:.2} GB", Bytes as f64 / GB as f64)
		} else if Bytes >= MB {
			format!("{:.2} MB", Bytes as f64 / MB as f64)
		} else if Bytes >= KB {
			format!("{:.2} KB", Bytes as f64 / KB as f64)
		} else {
			format!("{} B", Bytes)
		}
	}

	/// Parse a duration of `ms`, `s`, `m` and `h` components (for example
	/// `1h30m`, `1.5s`, `500ms`) into milliseconds, saturating on overflow.
	///
	/// # Errors
	///
	/// Returns `AirError::Internal` for a missing number, unparseable number,
	/// missing unit or unknown unit.
	pub fn ParseDurationToMillis(DurationStr: &str) -> Result<u64> {
		let input = DurationStr.trim().to_lowercase();

		let mut total_millis: u64 = 0;

		let mut pos = 0;

		while pos < input.len() {
			// Extract the numeric part
			let start = pos;

			while pos < input.len() {
				let Character =
					A!(Let_Some(input.chars().nth(pos), Character, {
						break;
					}));

				if !Character.is_ascii_digit() && Character != '.' {
					break;
				}

				pos += 1;
			}

			if start == pos {
				return Err(AirError::Internal(format!(
					"Invalid duration format: expected number at position {} \
					 in '{}'",
					pos, DurationStr
				)));
			}

			let num_str = &input[start..pos];

			let num_value: f64 = num_str.parse().map_err(|_| {
				AirError::Internal(format!(
					"Invalid number '{}' in duration '{}'",
					num_str, DurationStr
				))
			})?;

			// Extract the unit part
			let unit_start = pos;

			while pos < input.len()
				&& (match input.chars().nth(pos) {
					Some(c) => c.is_ascii_alphabetic(),
					None => false,
				}) {
				pos += 1;
			}

			if unit_start == pos || unit_start >= input.len() {
				return Err(AirError::Internal(format!(
					"Invalid duration format: missing unit in '{}'",
					DurationStr
				)));
			}

			let unit = &input[unit_start..pos];

			total_millis = total_millis.saturating_add(
				(num_value
					* (match unit {
						"ms" => 1.0,

						"s" => 1000.0,

						"m" => 60_000.0,

						"h" => 3_600_000.0,

						_ => {
							return Err(AirError::Internal(format!(
								"Invalid duration unit '{}', expected one of: ms, s, \
						 m, h",
								unit
							)));
						},
					})) as u64,
			);
		}

		Ok(total_millis)
	}

	use super::*;
}
