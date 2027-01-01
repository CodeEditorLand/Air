impl SecurityChecksumVerifier {
	/// Create a stateless verifier.
	pub fn New() -> Self { Self }
}

use std::path::Path;

use subtle::ConstantTimeEq;

use crate::{
	AirError,
	Result,
	Security::ChecksumVerifier::SecurityChecksumVerifier,
};
