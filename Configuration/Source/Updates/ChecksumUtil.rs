//! # Air::Updates::ChecksumUtil: standalone checksum helpers
//!
//! ## What this is
//!
//! Free checksum functions (`SHA256Hex`, `SHA512Hex`, `MD5Hex`,
//! `CRC32Hex`) mirroring `UpdateManager`'s private hashing so they can be
//! unit-tested and reused by the downloader.
//!
//! ## What it refuses
//!
//! - Nothing: they are pure digest functions; comparison against expected
//!   values belongs to the caller.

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
