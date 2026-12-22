//! # LibraryAir::Downloader: the download manager service
//!
//! ## Contract
//!
//! - `DownloadManager`, `RateLimit`, `Type`: the three children this module
//!   declares.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; `DownloadManager` owns the queue,
//!   transfers and verification, `RateLimit` owns token-bucket throttling and
//!   `Type` owns the shared value types.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod DownloadManager;

pub mod RateLimit;

pub mod Type;
