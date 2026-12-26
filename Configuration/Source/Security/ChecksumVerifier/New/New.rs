impl Struct {

	/// Create a stateless verifier.
	pub fn New() -> Self { Self }
}

use std::path::Path;

use sha2::{Digest, Sha256};

use subtle::ConstantTimeEq;

use crate::{AirError, Result, Security::ChecksumVerifier::Struct};
