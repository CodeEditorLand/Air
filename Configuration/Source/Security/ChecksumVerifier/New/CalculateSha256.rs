impl Struct {
	/// Calculate the lowercase SHA-256 hex digest of a file.
	///
	/// # Errors
	///
	/// Returns `AirError::FileSystem` when the file cannot be read.
	pub async fn CalculateSha256(&self, file_path:&Path) -> Result<String> {
		let content = tokio::fs::read(file_path).await.map_err(|e| {
			AirError::FileSystem(format!("Failed to read file: {}", e))
		})?;

		let mut hasher = Sha256::new();

		hasher.update(&content);

		// sha2 0.11: see note in Indexing/Scan/ScanFile.rs - `hex::encode`
		// replaces the removed `LowerHex` impl on the digest output.
		let checksum = hex::encode(hasher.finalize());

		Ok(checksum)
	}
}

use std::path::Path;
use sha2::{Digest, Sha256};
use subtle::ConstantTimeEq;
use crate::AirError;
use crate::Result;
use crate::Security::ChecksumVerifier::Struct;
