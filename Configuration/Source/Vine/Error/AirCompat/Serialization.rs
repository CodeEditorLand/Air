impl Struct {

	/// Builds [`VineError::RPCError`] tagged with a `serialization:`
	/// prefix. Use [`VineError::SerializationError`] directly when
	/// constructing from a `serde_json::Error` source.
	pub fn Serialization(Message:impl Into<String>) -> VineError {
		VineError::RPCError(format!("serialization: {}", Message.into()))
	}
}

use Vine::Error::VineError::Enum as VineError;

use crate::Vine::Error::AirCompat::Struct;
