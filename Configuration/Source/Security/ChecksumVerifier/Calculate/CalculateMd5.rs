use std::path::Path;
use sha2::{Digest, Sha256};
use subtle::ConstantTimeEq;
use crate::AirError;
use crate::Result;
use crate::Security::ChecksumVerifier::Struct;

impl Struct {
	/// Calculate the legacy MD5 hex digest of a file.
	///
	/// # Errors
	///
	/// Returns `AirError::FileSystem` when the file cannot be read.
	pub async fn CalculateMd5(&self, file_path:&Path) -> Result<String> {
		Ok(format!(
			"{:x}",
			md5::compute(&tokio::fs::read(file_path).await.map_err(|e| {
				AirError::FileSystem(format!("Failed to read file: {}", e))
			})?)
		))
	}
}
