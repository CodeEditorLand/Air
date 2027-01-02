//! # LibraryAir::Vine::Error::AirCompat::Serialization: builds [`VineError::RPCError`] tagged with a `serialization:` prefix

impl ErrorAirCompat {
	/// Builds [`VineError::RPCError`] tagged with a `serialization:`
	/// prefix. Use [`VineError::SerializationError`] directly when
	/// constructing from a `serde_json::Error` source.
	pub fn Serialization(Message: impl Into<String>) -> VineError {
		VineError::RPCError(format!("serialization: {}", Message.into()))
	}
}

use Vine::Error::VineError::ErrorVineError as VineError;

use crate::Vine::Error::AirCompat::ErrorAirCompat;
