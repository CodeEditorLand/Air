//! # Air::Downloader: the download manager service
//!
//! ## What this is
//!
//! The module interface for the central download authority (extension VSIX,
//! package fetching, runtime updates, asset management) with resilience,
//! streaming, verification and priority queuing; it declares `DownloadManager`,
//! `RateLimit` and `Type` and holds no definition of its own.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a declaration file; `DownloadManager` owns
//!   download errors and verification.
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod DownloadManager;

pub mod RateLimit;

pub mod Type;
