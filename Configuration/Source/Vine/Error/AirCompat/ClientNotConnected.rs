//! # LibraryAir::Vine::Error::AirCompat::ClientNotConnected: builds [`VineError::ClientNotConnected`] with `Identifier`

impl ErrorAirCompat {
	/// Builds [`VineError::ClientNotConnected`] with `Identifier`.
	pub fn ClientNotConnected(Identifier: impl Into<String>) -> VineError {
		VineError::ClientNotConnected(Identifier.into())
	}
}

use Vine::Error::VineError::ErrorVineError as VineError;

use crate::Vine::Error::AirCompat::ErrorAirCompat;
