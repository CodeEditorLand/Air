//! # Air::Updates::Type: update lifecycle value types
//!
//! ## Contract
//!
//! - Defines the serializable value types shared by `UpdateManager`, IPC
//!   handlers and tests: `UpdateChannel`, `PackageFormat`, `RollbackState`,
//!   `InstallationStatus`, `UpdateStatus`, `UpdateInfo`, `PlatformMetadata` and
//!   `UpdateTelemetry`.
//! - `UpdateChannel::AsStr(&self) -> &'static str`: returns `stable`,
//!   `insiders` or `preview`.
//! - `InstallationStatus::{IsCancellable, IsError, IsInProgress}(&self) ->
//!   bool`: classify the current installation state.
//! - `MUST` keep `Failed(String)` distinct from `Completed`, so a failed
//!   installation is never reported as finished (mechanism: enum variants).
//!
//! ## Limits
//!
//! - Nothing at this level: value types only; `UpdateManager` owns transitions
//!   and verification.
//! - These types duplicate siblings in the same module (`UpdateChannel`,
//!   `PackageFormat`, `RollbackState`, `InstallationStatus`, `UpdateInfo`,
//!   `UpdateStatus`, `PlatformMetadata`, `UpdateTelemetry`); they are not the
//!   canonical definitions.

use std::{collections::HashMap, path::PathBuf};

use serde::{Deserialize, Serialize};

/// Update distribution channel.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq)]
pub enum UpdateChannel {

	/// Stable release channel.
	Stable,

	/// Insiders channel.
	Insiders,

	/// Preview channel.
	Preview,
}

impl UpdateChannel {

	/// Lowercase channel name used in configuration and telemetry.
	pub fn AsStr(&self) -> &'static str {
		match self {
			UpdateChannel::Stable => "stable",

			UpdateChannel::Insiders => "insiders",

			UpdateChannel::Preview => "preview",
		}
	}
}

/// Supported OS package formats.
#[derive(Debug, Clone, Copy)]
pub enum PackageFormat {

	/// Windows `.exe` installer.
	WindowsExe,

	/// macOS `.dmg` disk image.
	MacOSDmg,

	/// Linux AppImage bundle.
	LinuxAppImage,

	/// Debian `.deb` package.
	LinuxDeb,

	/// RPM package.
	LinuxRpm,
}

/// Snapshot of a rollback point created before applying an update.
#[derive(Debug, Clone)]
pub struct RollbackState {

	/// Version being backed up.
	pub version:String,

	/// Directory containing the backup.
	pub backup_path:PathBuf,

	/// UTC time at which the backup was created.
	pub timestamp:chrono::DateTime<chrono::Utc>,

	/// SHA-256 checksum of the backup directory contents.
	pub checksum:String,
}

/// Fine-grained installation lifecycle state.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum InstallationStatus {

	/// No update operation in progress.
	NotStarted,

	/// Verifying disk space and prerequisites.
	CheckingPrerequisites,

	/// Downloading update package.
	Downloading,

	/// Download paused (resumable).
	Paused,

	/// Verifying cryptographic signatures.
	VerifyingSignature,

	/// Verifying checksums (SHA256, MD5, etc.).
	VerifyingChecksums,

	/// Staging update for pre-installation verification.
	Staging,

	/// Creating backup before applying update.
	CreatingBackup,

	/// Installing update.
	Installing,

	/// Installation completed, awaiting restart.
	Completed,

	/// Rolling back due to installation failure.
	RollingBack,

	/// Installation failed with error message.
	Failed(String),
}

impl InstallationStatus {

	/// Check if the current status allows cancellation.
	pub fn IsCancellable(&self) -> bool {
		matches!(
			self,

			InstallationStatus::Downloading
				| InstallationStatus::Paused
				| InstallationStatus::Staging
				| InstallationStatus::NotStarted
		)
	}

	/// Check if the current status represents an error.
	pub fn IsError(&self) -> bool {
		matches!(self, InstallationStatus::Failed(_))
	}

	/// Check if the current status represents progress.
	pub fn IsInProgress(&self) -> bool {
		matches!(
			self,

			InstallationStatus::CheckingPrerequisites
				| InstallationStatus::Downloading
				| InstallationStatus::VerifyingSignature
				| InstallationStatus::VerifyingChecksums
				| InstallationStatus::Staging
				| InstallationStatus::CreatingBackup
				| InstallationStatus::Installing
		)
	}
}

/// Live status snapshot surfaced to Mountain and IPC callers.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateStatus {

	/// Last time updates were checked.
	pub last_check:Option<chrono::DateTime<chrono::Utc>>,

	/// Whether an update is available.
	pub update_available:bool,

	/// Current installed version.
	pub current_version:String,

	/// Available version (if any).
	pub available_version:Option<String>,

	/// Download progress (0.0 to 100.0).
	pub download_progress:Option<f32>,

	/// Current installation status.
	pub installation_status:InstallationStatus,

	/// Update channel being used.
	pub update_channel:UpdateChannel,

	/// Size of available update in bytes.
	pub update_size:Option<u64>,

	/// Release notes for available update.
	pub release_notes:Option<String>,

	/// Whether update requires restart.
	pub requires_restart:bool,

	/// Download speed in bytes per second.
	pub download_speed:Option<f64>,

	/// Estimated time remaining in seconds.
	pub eta_seconds:Option<u64>,

	/// Last error message (if any).
	pub last_error:Option<String>,
}

/// Manifest returned by the update server for an available release.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateInfo {

	/// Semantic version (e.g., "1.2.3").
	pub version:String,

	/// Download URL for the update package.
	pub download_url:String,

	/// Release notes and changelog.
	pub release_notes:String,

	/// Primary checksum (SHA256 recommended).
	pub checksum:String,

	/// Alternative checksums for verification.
	pub checksums:HashMap<String, String>,

	/// Size of update package in bytes.
	pub size:u64,

	/// When the update was published.
	pub published_at:chrono::DateTime<chrono::Utc>,

	/// Whether this update is mandatory.
	pub is_mandatory:bool,

	/// Whether update requires application restart.
	pub requires_restart:bool,

	/// Minimum compatible version.
	pub min_compatible_version:Option<String>,

	/// Delta update URL (if available for incremental update).
	pub delta_url:Option<String>,

	/// Delta update checksum (if available).
	pub delta_checksum:Option<String>,

	/// Delta update size (if available).
	pub delta_size:Option<u64>,

	/// Cryptographic signature (Ed25519 or PGP).
	pub signature:Option<String>,

	/// Platform-specific metadata.
	pub platform_metadata:Option<PlatformMetadata>,
}

/// Platform-specific fields inside an `UpdateInfo`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PlatformMetadata {

	/// Package format (exe, dmg, appimage, etc.).
	pub package_format:String,

	/// Installation instructions.
	pub install_instructions:Vec<String>,

	/// Required disk space in bytes.
	pub required_disk_space:u64,

	/// Whether admin privileges are required.
	pub requires_admin:bool,

	/// Additional platform-specific parameters.
	pub additional_params:HashMap<String, serde_json::Value>,
}

/// Analytics record emitted after every update operation.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UpdateTelemetry {

	/// Unique telemetry event identifier.
	pub event_id:String,

	/// Current installed version.
	pub current_version:String,

	/// Version targeted by the operation.
	pub target_version:String,

	/// Update channel name.
	pub channel:String,

	/// Platform identifier (`platform/arch`).
	pub platform:String,

	/// Operation type (check, download, install, rollback).
	pub operation:String,

	/// Whether the operation succeeded.
	pub success:bool,

	/// Duration in milliseconds.
	pub duration_ms:u64,

	/// Download size in bytes, when applicable.
	pub download_size:Option<u64>,

	/// Error message when the operation failed.
	pub error_message:Option<String>,

	/// UTC timestamp of the event.
	pub timestamp:chrono::DateTime<chrono::Utc>,
}
