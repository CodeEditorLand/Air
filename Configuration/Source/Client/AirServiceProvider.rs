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

// --- Authentication ---

pub mod Authenticate;

pub mod CheckForUpdates;

pub mod DownloadUpdate;

// --- Downloads ---

pub mod DownloadFile;

pub mod DownloadStream;

// --- Indexing ---

pub mod GetFileInfo;

pub mod IndexFiles;

pub mod SearchFiles;

// --- Status + monitoring ---

pub mod GetMetrics;

pub mod GetStatus;

// --- Resource management ---

pub mod GetResourceUsage;

pub mod SetResourceLimits;

// --- Configuration ---

pub mod GetConfiguration;

pub mod UpdateConfiguration;

// --- ApplyUpdate ---

pub mod ApplyUpdate;

// --- Restart ---

pub mod Restart;

// --- Provider core ---

use std::sync::Arc;

use crate::{
	AirError,
	Client::AirClient::{AirClient, DefaultAirServerAddress},
	dev_log,
};

/// High-level provider over [`AirClient`]. Holds the client in an
/// `Arc` so consumers can share one channel across the application.
#[derive(Debug, Clone)]
pub struct AirServiceProvider {
	/// Shared underlying gRPC client.
	client:Arc<AirClient>,
}

impl AirServiceProvider {
	/// Connects to the Air daemon at `address` and returns a ready-to-use
	/// provider.
	///
	/// # Errors
	///
	/// Returns `AirError::Validation` when `address` is malformed and
	/// `AirError::Network` when the connection attempt fails; forwards errors
	/// from [`AirClient::new`].
	pub async fn new(address:String) -> Result<Self, AirError> {
		dev_log!(
			"grpc",
			"[AirServiceProvider] Creating AirServiceProvider at: {}",
			address
		);

		dev_log!(
			"grpc",
			"[AirServiceProvider] AirServiceProvider created successfully"
		);

		Ok(Self { client:Arc::new(AirClient::new(&address).await?) })
	}

	/// Connects using [`DefaultAirServerAddress`].
	///
	/// # Errors
	///
	/// Returns `AirError::Validation` or `AirError::Network` from
	/// [`AirClient::new`].
	pub async fn NewDefault() -> Result<Self, AirError> {
		Self::new(DefaultAirServerAddress.to_string()).await
	}

	/// Wraps an existing [`AirClient`] handle. Useful when the gRPC
	/// channel is created elsewhere or shared with a non-provider call
	/// site.
	pub fn FromClient(Client:Arc<AirClient>) -> Self {
		dev_log!(
			"grpc",
			"[AirServiceProvider] Creating AirServiceProvider from existing \
			 client"
		);

		Self { client:Client }
	}

	/// Shared reference to the underlying client.
	pub fn Client(&self) -> &Arc<AirClient> { &self.client }

	/// Whether the underlying client is connected.
	pub fn IsConnected(&self) -> bool { self.client.IsConnected() }

	/// Address string the underlying client was created with.
	pub fn Address(&self) -> &str { self.client.address() }
}
