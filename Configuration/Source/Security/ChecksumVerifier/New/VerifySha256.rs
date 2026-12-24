use std::path::Path;
use sha2::{Digest, Sha256};
use subtle::ConstantTimeEq;
use crate::AirError;
use crate::Result;
use crate::Security::ChecksumVerifier::Struct;

impl Struct {
	/// Verify a file against `expected_checksum` with constant-time comparison.
	///
	/// # Errors
	///
	/// Propagates the read error from `CalculateSha256`.
	pub async fn VerifySha256(
		&self,

		file_path:&Path,

		expected_checksum:&str,
	) -> Result<bool> {
		let actual = self.CalculateSha256(file_path).await?;

		// Use constant-time comparison
		let actual_bytes = actual.as_bytes();

		let result = actual_bytes.ct_eq(expected_checksum.as_bytes());

		Ok(result.into())
	}
}
