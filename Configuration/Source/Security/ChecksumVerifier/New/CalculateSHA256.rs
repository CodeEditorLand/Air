//! # LibraryAir::Security::ChecksumVerifier::New::CalculateSHA256: calculate the lowercase SHA-256 hex digest of a file

impl SecurityChecksumVerifier {
	/// Calculate the lowercase SHA-256 hex digest of a file.
	///
	/// # Errors
	///
	/// Returns `AirError::FileSystem` when the file cannot be read.
	pub async fn CalculateSHA256(&self, file_path: &Path) -> Result<String> {
		let (Digest, _) =
			Hosted::Digest::Stream::Read(file_path).map_err(|e| {
				AirError::FileSystem(format!("Failed to read file: {}", e))
			})?;

		Ok(Digest)
	}
}

use std::path::Path;

use subtle::ConstantTimeEq;

use crate::{
	AirError,
	Result,
	Security::ChecksumVerifier::SecurityChecksumVerifier,
};
