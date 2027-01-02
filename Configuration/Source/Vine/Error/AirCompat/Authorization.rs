//! # LibraryAir::Vine::Error::AirCompat::Authorization: builds [`VineError::RPCError`] tagged with an `authz:` prefix

impl ErrorAirCompat {
	/// Builds [`VineError::RPCError`] tagged with an `authz:` prefix.
	pub fn Authorization(Message: impl Into<String>) -> VineError {
		VineError::RPCError(format!("authz: {}", Message.into()))
	}
}

use Vine::Error::VineError::ErrorVineError as VineError;

use crate::Vine::Error::AirCompat::ErrorAirCompat;
