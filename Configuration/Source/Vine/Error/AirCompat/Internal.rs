//! # LibraryAir::Vine::Error::AirCompat::Internal: maps onto [`VineError::InvalidState`]

impl ErrorAirCompat {
	/// Maps onto [`VineError::InvalidState`].
	pub fn Internal(Message: impl Into<String>) -> VineError {
		VineError::InvalidState(Message.into())
	}
}

use Vine::Error::VineError::ErrorVineError as VineError;

use crate::Vine::Error::AirCompat::ErrorAirCompat;
