//! # LibraryAir::Updates::Checksum::ChecksumUtil::SHA256File: SHA-256 hex digest of a file at `path`

/// SHA-256 hex digest of a file at `path`.
///
/// # Errors
///
/// Returns the `std::io::Error` from reading `<path>`.
pub async fn Fn(path: &std::path::Path) -> Result<String, std::io::Error> {
	let content = tokio::fs::read(path).await?;

	Ok(SHA256Hex(&content))
}

use crate::Updates::Checksum::ChecksumUtil::SHA256Hex::Fn as SHA256Hex;
