//! # LibraryAir::Client::AirClient::IntoRequestExt: request wrapper trait
//!
//! ## Contract
//!
//! - `AirClientIntoRequestExt`: converts any sized value into a `tonic::Request<T>`;
//!   blanket-implemented for every `T` in `ImplForT`.
//!
//! ## Limits
//!
//! - The current per-domain method impls call `tonic::Request::new` directly
//!   instead of `into_request()`.

/// Helper trait for converting any value into a `tonic::Request<T>`.
///
/// Implemented for every `T` via the blanket impl below. The current
/// per-domain method impls call `tonic::Request::new` directly instead of
/// `into_request()`.
pub trait AirClientIntoRequestExt {

	/// Wraps `self` in a `tonic::Request`.
	fn into_request(self) -> tonic::Request<Self>
	where
		Self: Sized, {
		tonic::Request::new(self)
	}
}

pub mod ImplForT;
