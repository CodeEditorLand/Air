impl Struct {

	/// Maps onto [`VineError::InvalidState`].
	pub fn Internal(Message:impl Into<String>) -> VineError {
		VineError::InvalidState(Message.into())
	}
}

use Vine::Error::VineError::Enum as VineError;

use crate::Vine::Error::AirCompat::Struct;
