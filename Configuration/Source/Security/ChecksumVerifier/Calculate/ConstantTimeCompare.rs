//! # LibraryAir::Security::ChecksumVerifier::Calculate::ConstantTimeCompare: compare two strings in constant time for equal lengths; returns `false` when lengths differ

impl SecurityChecksumVerifier {
	/// Compare two strings in constant time for equal lengths; returns `false`
	/// when lengths differ.
	pub fn ConstantTimeCompare(&self, a: &str, b: &str) -> bool {
		if a.len() != b.len() {
			return false;
		}

		a.as_bytes().ct_eq(b.as_bytes()).into()
	}
}

use std::path::Path;

use subtle::ConstantTimeEq;

use crate::{
	AirError,
	Result,
	Security::ChecksumVerifier::SecurityChecksumVerifier,
};
