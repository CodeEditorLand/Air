//! # LibraryAir::Vine::Error::AirCompat::Authentication: builds [`VineError::RPCError`] tagged with an `auth:` prefix so log greps still hit

impl ErrorAirCompat {
	/// Builds [`VineError::RPCError`] tagged with an `auth:` prefix so log
	/// greps still hit.
	pub fn Authentication(Message: impl Into<String>) -> VineError {
		VineError::RPCError(format!("auth: {}", Message.into()))
	}
}

use Vine::Error::VineError::ErrorVineError as VineError;

use crate::Vine::Error::AirCompat::ErrorAirCompat;
