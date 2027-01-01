//! # LibraryAir::Client::AirClient: gRPC client for the Air daemon
//!
//! ## Contract
//!
//! - `DefaultAirServerAddress::Const` is `"[::1]:50053"`, the Air Vine server
//!   port.
//! - `Struct::new(<Address>) -> Result<Struct, AirError>`: parses `<Address>`
//!   as a tonic `Endpoint`, connects, and keeps the original string for
//!   `address()` and `Debug`.
//! - `Struct::IsConnected() -> bool` and `address() -> &str`: report whether a
//!   channel is stored and the original address string.
//! - `Struct::Client() -> Option<&Arc<Mutex<AirServiceClient<Channel>>>>`:
//!   exposes the shared channel handle to the per-domain RPC blocks.
//! - `IntoRequestExt::AirClientIntoRequestExt::into_request(self) -> tonic::Request<Self>`: wraps
//!   a sized value in a `tonic::Request`; blanket-implemented for every `T` in
//!   `IntoRequestExt::ImplForT`.
//! - `MUST` keep clones sharing one `Arc<Mutex<...>>` channel.
//! - Refuses a malformed address with `AirError::Validation` and a failed
//!   connection with `AirError::Network` (mechanism: `Result`, `map_err`).
//!
//! ## Limits
//!
//! - Declares the `DTO`, `RPC` and `Core` children but implements no RPC
//!   itself; each child owns its `impl Struct` block.
//! - No reconnect or retry: once `new` fails, no channel is stored.
//!
//! Schema index: this file holds the `ClientAirClient` declaration and declares its
//! children.

/// Air gRPC client wrapper.
///
/// Thread-safe via `Arc<Mutex<...>>`. Clones share the same underlying
/// channel - clone is cheap (Arc ref-count bump). The `address` field is
/// kept as the string the caller passed in so logs / `Debug` see the
/// original form (`http://[::1]:50053`, etc.).
#[derive(Clone)]
pub struct ClientAirClient {

	/// Underlying tonic gRPC client wrapped in `Arc<Mutex<>>` for shared,
	/// thread-safe access from multiple call sites.
	client:Option<Arc<Mutex<AirServiceClient<Channel>>>>,

	/// Address of the Air daemon.
	address:String,
}

pub mod DTO;

pub mod RPC;

pub mod Core;

pub mod DefaultAirServerAddress;

pub mod IntoRequestExt;

use std::sync::Arc;

use tokio::sync::Mutex;

use tonic::transport::Channel;

use crate::Vine::Generated::air::air_service_client::AirServiceClient;
