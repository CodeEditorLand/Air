impl Struct {

	/// Builds [`VineError::RequestTimeout`] with `SideCarIdentifier` and
	/// `TimeoutMilliseconds` set to placeholder defaults; the message is
	/// stored in `MethodName`.
	pub fn Timeout(Message:impl Into<String>) -> VineError {
		VineError::RequestTimeout {
			MethodName:Message.into(),

			SideCarIdentifier:"unknown".to_string(),

			TimeoutMilliseconds:0,
		}
	}
}

use Vine::Error::VineError::Enum as VineError;

use crate::Vine::Error::AirCompat::Struct;
