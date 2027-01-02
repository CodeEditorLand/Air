//! # LibraryAir::Vine::Error::AirCompat::TimeoutWith: builds [`VineError::RequestTimeout`] with the real sidecar identifier, timeout in milliseconds and method name

impl ErrorAirCompat {
	/// Builds [`VineError::RequestTimeout`] with the real sidecar identifier,
	/// timeout in milliseconds and method name.
	pub fn TimeoutWith(
		SideCarIdentifier: impl Into<String>,

		TimeoutMilliseconds: u64,

		MethodName: impl Into<String>,
	) -> VineError {
		VineError::RequestTimeout {
			MethodName: MethodName.into(),

			SideCarIdentifier: SideCarIdentifier.into(),

			TimeoutMilliseconds,
		}
	}
}

use Vine::Error::VineError::ErrorVineError as VineError;

use crate::Vine::Error::AirCompat::ErrorAirCompat;
