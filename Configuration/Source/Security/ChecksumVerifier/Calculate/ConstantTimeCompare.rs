use std::path::Path;
use sha2::{Digest, Sha256};
use subtle::ConstantTimeEq;
use crate::AirError;
use crate::Result;
use crate::Security::ChecksumVerifier::Struct;

impl Struct {
	/// Compare two strings in constant time for equal lengths; returns `false`
	/// when lengths differ.
	pub fn ConstantTimeCompare(&self, a:&str, b:&str) -> bool {
		if a.len() != b.len() {
			return false;
		}

		a.as_bytes().ct_eq(b.as_bytes()).into()
	}
}
