//! # LibraryAir::Security::ChecksumVerifier::Calculate::CalculateSHA256Bytes: calculate the lowercase SHA-256 hex digest of a byte slice

impl SecurityChecksumVerifier {
	/// Calculate the lowercase SHA-256 hex digest of a byte slice.
	pub fn CalculateSHA256Bytes(&self, data: &[u8]) -> String {
		Hosted::Digest::Bytes::Fn(data)
	}
}

use std::path::Path;

use subtle::ConstantTimeEq;

use crate::{
	AirError,
	Result,
	Security::ChecksumVerifier::SecurityChecksumVerifier,
};
