//! # LibraryAir::Vine::Error::AirCompat::Timeout: builds [`VineError::RequestTimeout`] with `SideCarIdentifier` and `TimeoutMilliseconds` set to placeholder defaults (`"unknown"` and `0`); the message is stored in `MethodName`

impl ErrorAirCompat {
	/// Builds [`VineError::RequestTimeout`] with `SideCarIdentifier` and
	/// `TimeoutMilliseconds` set to placeholder defaults (`"unknown"` and
	/// `0`); the message is stored in `MethodName`. Use `TimeoutWith` when the
	/// sidecar identifier and timeout are known.
	pub fn Timeout(Message: impl Into<String>) -> VineError {
		VineError::RequestTimeout {
			MethodName: Message.into(),

			SideCarIdentifier: "unknown".to_string(),

			TimeoutMilliseconds: 0,
		}
	}
}

use Vine::Error::VineError::ErrorVineError as VineError;

use crate::Vine::Error::AirCompat::ErrorAirCompat;
