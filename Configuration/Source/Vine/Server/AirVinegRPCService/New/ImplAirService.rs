//! # LibraryAir::Vine::Server::AirVinegRPCService::New::ImplAirService: Air gRPC service trait implementation leaves
//!
//! ## Contract
//!
//! - `AirService`: the single `impl AirService for ServerAirVinegRPCService`;
//!   each trait method delegates to the one-RPC leaf in its category.
//! - `Authentication`: `Authenticate` tracks the connection and authenticates
//!   `username`, `password` and `provider` through
//!   `AuthService.AuthenticateUser`.
//! - `Updates`: `CheckForUpdates` queries `UpdateManager.CheckForUpdates`;
//!   `DownloadUpdate` validates the URL and destination then downloads through
//!   `DownloadManager.DownloadFile`; `ApplyUpdate` validates the staged file,
//!   prepares a rollback backup, calls `UpdateManager.VerifyUpdate(path, None)`
//!   and triggers graceful shutdown after replying.
//! - `Download`: `DownloadFile` resolves the destination and downloads through
//!   `DownloadFileWithRetry` with progress callbacks; `DownloadStream` streams
//!   range-validated chunks and reports errors in `DownloadStreamResponse`.
//! - `Indexing`: `IndexFiles` calls `FileIndexer.IndexDirectory`; `SearchFiles`
//!   calls `FileIndexer.SearchFiles`; `GetFileInfo` reads filesystem metadata,
//!   detects the MIME type and computes a SHA-256 checksum.
//! - `Monitoring`: `GetStatus`, `HealthCheck`, `GetMetrics`, `GetResourceUsage`
//!   and `SetResourceLimits` report or adjust application state metrics,
//!   resource usage, service health and limits.
//! - `Configuration`: `GetConfiguration` and `UpdateConfiguration` read and
//!   apply configuration; `Restart` requests a daemon restart or restarts a
//!   named service in place.
//!
//! ## Limits
//!
//! - `HealthCheck` reports healthy unless a recorded service is stopping,
//!   stopped or in error; it does not consult `HealthCheckManager`.
//! - `Restart` refuses unknown service names; an empty `service` signals the
//!   daemon loop to shut down and relaunch.
//!
//! ## Hierarchy
//!
//! - `AirService`: `impl AirService for ServerAirVinegRPCService` delegating
//!   every RPC method to its leaf.
//! - `Authentication`: `Authenticate`.
//! - `Configuration`: `GetConfiguration`, `UpdateConfiguration`, `Restart`.
//! - `Download`: `DownloadFile`, `DownloadStream`.
//! - `Indexing`: `IndexFiles`, `SearchFiles`, `GetFileInfo`.
//! - `Monitoring`: `GetStatus`, `HealthCheck`, `GetMetrics`,
//!   `GetResourceUsage`, `SetResourceLimits`.
//! - `Updates`: `CheckForUpdates`, `DownloadUpdate`, `ApplyUpdate`.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

#[path = "ImplAirService/AirService.rs"]
pub mod AirService;

#[path = "ImplAirService/Authentication.rs"]
pub mod Authentication;

#[path = "ImplAirService/Configuration.rs"]
pub mod Configuration;

#[path = "ImplAirService/Download.rs"]
pub mod Download;

#[path = "ImplAirService/Indexing.rs"]
pub mod Indexing;

#[path = "ImplAirService/Monitoring.rs"]
pub mod Monitoring;

#[path = "ImplAirService/Updates.rs"]
pub mod Updates;
