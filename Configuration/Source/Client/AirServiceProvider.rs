//! # Air::Client::AirServiceProvider: high-level client façade
//!
//! ## What this is
//!
//! The provider over `AirClient`: generates request ids via
//! `Utility::GenerateRequestID`, issues the gRPC call and returns `AirError`
//! on failure. Compared with raw `AirClient`, it hides request-id plumbing,
//! returns ergonomic shapes (`CheckForUpdates` collapses no-update into
//! `Ok(None)`) and shares one `Arc<AirClient>` channel; per-domain methods
//! live one-per-file (`Authenticate`, `CheckForUpdates`, `DownloadUpdate`,
//! `DownloadFile`, `DownloadStream`, `GetFileInfo`, `IndexFiles`,
//! `SearchFiles`, `GetMetrics`, `GetStatus`, `GetResourceUsage`,
//! `SetResourceLimits`, `GetConfiguration`, `UpdateConfiguration`,
//! `ApplyUpdate`).
//!
//! ## What it refuses
//!
//! - Nothing locally: every method forwards the client's `AirError`;
//!   `new`/`NewDefault` return connection errors.
//! Schema index: this file declares its children and holds no definition of its
//! own.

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

// --- Provider core ---

use std::sync::Arc;

use crate::{
	AirError,
	Client::AirClient::{AirClient, DEFAULT_AIR_SERVER_ADDRESS},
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
	/// Forwards any error from [`AirClient::new`].
	pub async fn new(address:String) -> Result<Self, AirError> {
		dev_log!(
			"grpc",
			"[AirServiceProvider] Creating AirServiceProvider at: {}",
			address
		);

		let Client = AirClient::new(&address).await?;

		dev_log!(
			"grpc",
			"[AirServiceProvider] AirServiceProvider created successfully"
		);

		Ok(Self { client:Arc::new(Client) })
	}

	/// Connects using [`DEFAULT_AIR_SERVER_ADDRESS`].
	pub async fn NewDefault() -> Result<Self, AirError> {
		Self::new(DEFAULT_AIR_SERVER_ADDRESS.to_string()).await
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
	pub fn IsConnected(&self) -> bool { self.client.is_connected() }

	/// Address of the Air daemon.
	pub fn Address(&self) -> &str { self.client.address() }
}
