//! # Air::Updates::ChecksumUtil: standalone checksum helpers
//!
//! ## Contract
//!
//! - `SHA256Hex(data) -> String`, `SHA512Hex(data) -> String`, `MD5Hex(data) ->
//!   String`, `CRC32Hex(data) -> String`: lowercase hex digests, with CRC-32
//!   zero-padded to 8 digits.
//! - `SHA256File(path) -> Result<String, io::Error>`: reads the file and
//!   returns its SHA-256 hex digest.
//! - `verify(data, algorithm, expected) -> bool`: compares `data`'s digest for
//!   `sha256`, `sha512`, `md5` or `crc32` (case-insensitive name) against
//!   `expected`.
//! - Refuses an unknown algorithm name when `verify` runs (mechanism: `match`
//!   returns `false`).
//!
//! ## Limits
//!
//! - Comparison is a case-sensitive string equality against lowercase hex; an
//!   uppercase expected digest fails.
//! - `verify` is not constant-time and reports an unknown algorithm the same
//!   way as a mismatch (`false`).
//! - `SHA256File` reads the whole file into memory.
//! - These helpers duplicate `UpdateManager`'s private hashing; they are not
//!   used by `UpdateManager`.

use sha2::{Digest, Sha256, Sha512};

/// SHA-256 hex digest of `data`.
pub fn SHA256Hex(data:&[u8]) -> String {
	let mut h = Sha256::new();

	h.update(data);

	hex::encode(h.finalize())
}

/// SHA-512 hex digest of `data`.
pub fn SHA512Hex(data:&[u8]) -> String {
	let mut h = Sha512::new();

	h.update(data);

	hex::encode(h.finalize())
}

/// MD5 hex digest of `data`.
pub fn MD5Hex(data:&[u8]) -> String {
	let digest = md5::compute(data);

	format!("{:x}", digest)
}

/// CRC-32 hex digest of `data` (8 hex digits, zero-padded).
pub fn CRC32Hex(data:&[u8]) -> String {
	let crc = crc32fast::hash(data);

	format!("{:08x}", crc)
}

/// SHA-256 hex digest of a file at `path`.
///
/// # Errors
///
/// Returns the `std::io::Error` from reading `<path>`.
pub async fn SHA256File(
	path:&std::path::Path,
) -> Result<String, std::io::Error> {
	let content = tokio::fs::read(path).await?;

	Ok(SHA256Hex(&content))
}

/// Verify `data` against an expected hex digest using the named algorithm.
/// Supported algorithms: `sha256`, `sha512`, `md5`, `crc32`.
/// Returns `true` on match, `false` on mismatch or unknown algorithm.
pub fn verify(data:&[u8], algorithm:&str, expected:&str) -> bool {
	let actual = match algorithm.to_lowercase().as_str() {
		"sha256" => SHA256Hex(data),

		"sha512" => SHA512Hex(data),

		"md5" => MD5Hex(data),

		"crc32" => CRC32Hex(data),

		_ => return false,
	};

	actual == expected
}
