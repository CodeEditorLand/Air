//! # LibraryAir::Vine::Error::AirCompat::Transport: builds [`VineError::RPCError`] tagged with a `transport:` prefix

impl ErrorAirCompat {
	/// Builds [`VineError::RPCError`] tagged with a `transport:` prefix.
	/// Use [`VineError::TonicTransportError`] directly when constructing
	/// from a `tonic::transport::Error` source.
	pub fn Transport(Message: impl Into<String>) -> VineError {
		VineError::RPCError(format!("transport: {}", Message.into()))
	}
}

use Vine::Error::VineError::ErrorVineError as VineError;

use crate::Vine::Error::AirCompat::ErrorAirCompat;
