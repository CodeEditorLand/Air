impl Struct {

	/// Builds [`VineError::RPCError`] tagged with an `auth:` prefix so log
	/// greps still hit.
	pub fn Authentication(Message:impl Into<String>) -> VineError {
		VineError::RPCError(format!("auth: {}", Message.into()))
	}
}

use Vine::Error::VineError::Enum as VineError;

use crate::Vine::Error::AirCompat::Struct;
