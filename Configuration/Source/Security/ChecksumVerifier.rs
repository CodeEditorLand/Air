//! # Air::Security::ChecksumVerifier: verify a file against its digest
//!
//! ## Contract
//!
//! - `New() -> Self`: creates a stateless verifier.
//! - `CalculateSha256(<Path>) -> Result<String>`: reads the file and returns
//!   its lowercase SHA-256 hex digest; a read error becomes
//!   `AirError::FileSystem` (mechanism: `Result`).
//! - `CalculateSha256Bytes(<Bytes>) -> String`: lowercase SHA-256 hex digest of
//!   a byte slice.
//! - `VerifySha256(<Path>, <Expected>) -> Result<bool>`: compares the computed
//!   hex digest with `Expected` using `subtle::ConstantTimeEq`.
//! - `CalculateMd5(<Path>) -> Result<String>`: legacy MD5 hex digest; a read
//!   error becomes `AirError::FileSystem` (mechanism: `Result`).
//! - `ConstantTimeCompare(<A>, <B>) -> bool`: compares two strings with
//!   `ConstantTimeEq`, returning `false` on a length mismatch.
//!
//! ## Limits
//!
//! - Constant-time comparison covers equal-length content only; both
//!   `VerifySha256` and `ConstantTimeCompare` return `false` immediately when
//!   lengths differ, so length is not hidden.
//! - `CalculateMd5` is legacy and not collision-resistant.
//! - The verifier does not stream files; each call reads the whole file into
//!   memory.

use std::path::Path;

use sha2::{Digest, Sha256};

use subtle::ConstantTimeEq;

use crate::{AirError, Result};

/// Checksum verification for file integrity.
pub struct Struct;

impl Struct {

	/// Create a stateless verifier.
	pub fn New() -> Self { Self }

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

		let expected_bytes = expected_checksum.as_bytes();

		let result = actual_bytes.ct_eq(expected_bytes);

		Ok(result.into())
	}

	/// Calculate the lowercase SHA-256 hex digest of a byte slice.
	pub fn CalculateSha256Bytes(&self, data:&[u8]) -> String {
		let mut hasher = Sha256::new();

		hasher.update(data);

		hex::encode(hasher.finalize())
	}

	/// Calculate the legacy MD5 hex digest of a file.
	///
	/// # Errors
	///
	/// Returns `AirError::FileSystem` when the file cannot be read.
	pub async fn CalculateMd5(&self, file_path:&Path) -> Result<String> {
		let content = tokio::fs::read(file_path).await.map_err(|e| {
			AirError::FileSystem(format!("Failed to read file: {}", e))
		})?;

		let digest = md5::compute(&content);

		Ok(format!("{:x}", digest))
	}

	/// Compare two strings in constant time for equal lengths; returns `false`
	/// when lengths differ.
	pub fn ConstantTimeCompare(&self, a:&str, b:&str) -> bool {
		if a.len() != b.len() {
			return false;
		}

		a.as_bytes().ct_eq(b.as_bytes()).into()
	}
}
