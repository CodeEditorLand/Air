impl Struct {

	/// Calculate the lowercase SHA-256 hex digest of a file.
	///
	/// # Errors
	///
	/// Returns `AirError::FileSystem` when the file cannot be read.
	pub async fn CalculateSHA256(&self, file_path:&Path) -> Result<String> {
		let content = tokio::fs::read(file_path).await.map_err(|e| {
			AirError::FileSystem(format!("Failed to read file: {}", e))
		})?;

		Ok(Hosted::Digest::Bytes::Fn(&content))
	}
}

use std::path::Path;

use subtle::ConstantTimeEq;

use crate::{AirError, Result, Security::ChecksumVerifier::Struct};
