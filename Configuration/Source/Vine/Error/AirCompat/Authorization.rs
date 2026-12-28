impl Struct {

	/// Builds [`VineError::RPCError`] tagged with an `authz:` prefix.
	pub fn Authorization(Message:impl Into<String>) -> VineError {
		VineError::RPCError(format!("authz: {}", Message.into()))
	}
}

use Vine::Error::VineError::Enum as VineError;

use crate::Vine::Error::AirCompat::Struct;
