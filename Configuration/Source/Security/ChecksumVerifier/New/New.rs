impl Struct {
	/// Create a stateless verifier.
	pub fn New() -> Self { Self }
}

use std::path::Path;
use sha2::{Digest, Sha256};
use subtle::ConstantTimeEq;
use crate::AirError;
use crate::Result;
use crate::Security::ChecksumVerifier::Struct;
