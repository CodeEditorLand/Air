impl Struct {

	/// Builds [`VineError::ClientNotConnected`] with `Identifier`.
	pub fn ClientNotConnected(Identifier:impl Into<String>) -> VineError {
		VineError::ClientNotConnected(Identifier.into())
	}
}

use Vine::Error::VineError::Enum as VineError;

use crate::Vine::Error::AirCompat::Struct;
