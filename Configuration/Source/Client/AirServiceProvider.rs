//! # LibraryAir::Client::AirServiceProvider: high-level client facade
//!
//! ## Contract
//!
//! - `AirServiceProvider::new(<Address>) -> Result<AirServiceProvider,
//!   AirError>`: connects an `AirClient` and wraps it in an `Arc`;
//!   `NewDefault()` uses `DefaultAirServerAddress`.
//! - `FromClient(<Client>) -> AirServiceProvider`, `Client() ->
//!   &Arc<AirClient>`, `IsConnected() -> bool`, `Address() -> &str`: wrap and
//!   expose the shared client.
//! - Per-domain methods live one per child file and generate a request id via
//!   `Utility::GenerateRequestID` before forwarding to `AirClient`.
//! - Refuses a malformed address with `AirError::Validation` and a failed
//!   connection with `AirError::Network` (mechanism: `Result`,
//!   `AirClient::new`).
//!
//! ## Limits
//!
//! - Methods forward the client's `AirError`; the provider adds no retry or
//!   request-id validation of its own.
//!
//! Cohesive mechanism: the provider core and its per-domain method blocks share
//! the single `Arc<AirClient>` channel; splitting the core from its methods
//! would separate the handle from the type they extend.

use std::sync::Arc;

use crate::AirError;
use crate::Client::AirClient::Struct as AirClient;
use crate::Client::AirClient::DefaultAirServerAddress::Const as DefaultAirServerAddress;
use crate::dev_log;

pub mod Auth;

pub mod Updates;

pub mod Downloads;

pub mod Indexing;

pub mod Status;

pub mod Configuration;

pub mod Methods;

/// High-level provider over [`AirClient`]. Holds the client in an
/// `Arc` so consumers can share one channel across the application.
#[derive(Debug, Clone)]
pub struct Struct {
	/// Shared underlying gRPC client.
	client:Arc<AirClient>,
}
