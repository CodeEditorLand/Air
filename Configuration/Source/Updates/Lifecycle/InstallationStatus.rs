//! # LibraryAir::Updates::Lifecycle::InstallationStatus: update lifecycle state
//!
//! ## Contract
//!
//! - `InstallationStatus`: serializable lifecycle state from `NotStarted`
//!   through `CheckingPrerequisites`, `Downloading`, `Paused`,
//!   `VerifyingSignature`, `VerifyingChecksums`, `Staging`, `CreatingBackup`,
//!   `Installing`, `Completed`, `RollingBack` and `Failed(String)`.
//! - `IsCancellable(&self) -> bool`: true for `NotStarted`, `Downloading`,
//!   `Paused` and `Staging`.
//! - `IsError(&self) -> bool`: true only for `Failed(_)`.
//! - `IsInProgress(&self) -> bool`: true for `CheckingPrerequisites`,
//!   `Downloading`, `VerifyingSignature`, `VerifyingChecksums`, `Staging`,
//!   `CreatingBackup` and `Installing`.
//!
//! ## Limits
//!
//! - Nothing at this level: status enum only; `UpdateManager` owns transitions
//!   and does not enforce their order.
//! - `Paused` is cancellable but not in progress; `RollingBack`, `Completed`
//!   and `Failed(_)` are neither.

pub mod IsCancellable;

pub mod IsError;

pub mod IsInProgress;

/// Installation status with detailed state tracking.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum LifecycleInstallationStatus {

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

	/// Verifying checksums (SHA-256 primary; optional upstream-feed
	/// `sha512`/`crc32`/legacy `md5` additional checksums).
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

use serde::{Deserialize, Serialize};
