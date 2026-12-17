//! # Air::Updates: update management service
//!
//! ## What this is
//!
//! Air's update lifecycle: version checks, secure downloads with checksum and
//! signature verification, staged atomic installation, rollback, platform
//! packages (dmg/exe/AppImage/deb/rpm), channels (stable/insiders/preview),
//! delta updates, resume and backup; it declares `UpdateManager` and its
//! supporting records, history, telemetry and helpers.
//!
//! ## What it refuses
//!
//! - Unverified or failed installs: checksum/signature mismatches and
//!   installation failures roll back to the previous version.
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod ChecksumUtil;

pub mod DownloadSession;

pub mod InstallationStatus;

pub mod PackageFormat;

pub mod PlatformConfig;

pub mod PlatformDetect;

pub mod PlatformMetadata;

pub mod RollbackHistory;

pub mod RollbackState;

pub mod Type;

pub mod UpdateChannel;

pub mod UpdateInfo;

pub mod UpdateManager;

pub mod UpdateStatus;

pub mod UpdateTelemetry;

pub mod VersionCompare;
