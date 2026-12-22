//! # LibraryAir::Updates: update management module interface
//!
//! ## Contract
//!
//! - Declares the update children: checksum helpers, download sessions,
//!   installation status, package formats, platform configuration and metadata,
//!   rollback history and state, channels, update info, the update manager,
//!   status, telemetry and version comparison.
//! - `MUST NOT` hold any definition of its own.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; `UpdateManager` owns
//!   verification, installation and rollback.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod ChecksumUtil;

pub mod DownloadSession;

pub mod InstallationStatus;

pub mod PackageFormat;

pub mod PlatformConfig;

pub mod PlatformMetadata;

pub mod RollbackHistory;

pub mod RollbackState;

pub mod UpdateChannel;

pub mod UpdateInfo;

pub mod UpdateManager;

pub mod UpdateStatus;

pub mod UpdateTelemetry;

pub mod VersionCompare;
