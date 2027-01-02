//! # LibraryAir::Security::ChecksumVerifier::New::VerifySHA256: verify a file against `expected_checksum` with constant-time comparison

impl SecurityChecksumVerifier {
	/// Verify a file against `expected_checksum` with constant-time comparison.
	///
	/// # Errors
	///
	/// Propagates the read error from `CalculateSHA256`.
	pub async fn VerifySHA256(
		&self,

		file_path: &Path,

		expected_checksum: &str,
	) -> Result<bool> {
		let actual = self.CalculateSHA256(file_path).await?;

		// Use constant-time comparison
		let actual_bytes = actual.as_bytes();

		let result = actual_bytes.ct_eq(expected_checksum.as_bytes());

		Ok(result.into())
	}
}

use std::path::Path;

use subtle::ConstantTimeEq;

use crate::{
	AirError,
	Result,
	Security::ChecksumVerifier::SecurityChecksumVerifier,
};
