//! # LibraryAir::Downloader::Type: download lifecycle value types
//!
//! ## Contract
//!
//! - `DownloadState`, `DownloadPriority`, `DownloadStatus`, `QueuedDownload`,
//!   `DownloadResult`, `DownloadStatistics`, `ProgressCallback`,
//!   `DownloadConfig`: the shared data contract of `DownloadManager`, IPC
//!   callers and tests.
//! - `DownloadConfig::default()`: `ChunkSize` 1 MiB, `MaxRetries` 3,
//!   `TimeoutSecs` 300, `ValidateDiskSpace` true, `Normal` priority.
//!
//! ## Limits
//!
//! - Value types only: no state transitions, no validation and no verification;
//!   `DownloadManager` owns those.
//! - `ProgressCallback` is declared but the current manager registers and
//!   invokes no callbacks.

use std::{path::PathBuf, sync::Arc, time::Duration};

use serde::{Deserialize, Serialize};

pub mod DownloadState;

pub mod DownloadPriority;

pub mod DownloadStatus;

pub mod QueuedDownload;

pub mod DownloadResult;

pub mod DownloadStatistics;

pub mod ProgressCallback;

pub mod DownloadConfig;
