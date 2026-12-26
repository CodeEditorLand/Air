impl Struct {

	/// Calculate the lowercase SHA-256 hex digest of a byte slice.
	pub fn CalculateSHA256Bytes(&self, data:&[u8]) -> String {
		let mut hasher = Sha256::new();

		hasher.update(data);

		hex::encode(hasher.finalize())
	}
}

use std::path::Path;

use sha2::{Digest, Sha256};

use subtle::ConstantTimeEq;

use crate::{AirError, Result, Security::ChecksumVerifier::Struct};
