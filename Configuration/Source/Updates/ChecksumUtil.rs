//! # Air::Updates::ChecksumUtil: standalone checksum helpers
//!
//! ## Contract
//!
//! - `SHA256Hex(data) -> String`, `SHA512Hex(data) -> String`, `MD5Hex(data) ->
//!   String`, `CRC32Hex(data) -> String`: lowercase hex digests, with CRC-32
//!   zero-padded to 8 digits.
//! - `SHA256File(path) -> Result<String, io::Error>`: reads the file and
//!   returns its SHA-256 hex digest.
//! - `verify_detailed(data, algorithm, expected) -> VerifyOutcome`: compares
//!   `data`'s digest for `sha256`, `sha512`, `md5` or `crc32` (case-insensitive
//!   name) against `expected` (case-insensitive hex, trimmed) in constant time
//!   over the digest bytes and distinguishes `Match`, `Mismatch` and
//!   `UnknownAlgorithm`.
//! - `verify(data, algorithm, expected) -> bool`: convenience wrapper returning
//!   `true` only when `verify_detailed` reports `Match`.
//! - Refuses an unknown algorithm name when `verify_detailed` runs (mechanism:
//!   `match` returns `VerifyOutcome::UnknownAlgorithm`; `verify` maps it to
//!   `false`).
//!
//! ## Limits
//!
//! - A length mismatch is rejected before the constant-time loop.
//! - `verify` collapses `Mismatch` and `UnknownAlgorithm` to `false`; callers
//!   that need to tell them apart must call `verify_detailed`.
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

/// Outcome of comparing a digest against an expected value.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VerifyOutcome {
	/// The computed digest equals the expected hex digest.
	Match,

	/// The algorithm is known but the digest differs (or its length differs).
	Mismatch,

	/// The algorithm name is not one of `sha256`, `sha512`, `md5`, `crc32`.
	UnknownAlgorithm,
}

/// Verify `data` against an expected hex digest using the named algorithm,
/// distinguishing a mismatch from an unknown algorithm.
///
/// Supported algorithms: `sha256`, `sha512`, `md5`, `crc32`.
/// The comparison is case-insensitive hex (whitespace trimmed) and runs in
/// constant time over the digest bytes.
pub fn verify_detailed(
	data:&[u8],
	algorithm:&str,
	expected:&str,
) -> VerifyOutcome {
	let actual = match algorithm.to_lowercase().as_str() {
		"sha256" => SHA256Hex(data),

		"sha512" => SHA512Hex(data),

		"md5" => MD5Hex(data),

		"crc32" => CRC32Hex(data),

		_ => return VerifyOutcome::UnknownAlgorithm,
	};

	let ExpectedBytes = expected.trim().as_bytes();

	let ActualBytes = actual.as_bytes();

	if ExpectedBytes.len() != ActualBytes.len() {
		return VerifyOutcome::Mismatch;
	}

	let mut Diff:u8 = 0;

	for (A, B) in ActualBytes.iter().zip(ExpectedBytes.iter()) {
		Diff |= A.to_ascii_lowercase() ^ B.to_ascii_lowercase();
	}

	if Diff == 0 {
		VerifyOutcome::Match
	} else {
		VerifyOutcome::Mismatch
	}
}

/// Verify `data` against an expected hex digest using the named algorithm.
/// Supported algorithms: `sha256`, `sha512`, `md5`, `crc32`.
///
/// The comparison is case-insensitive hex (whitespace trimmed) and runs in
/// constant time over the digest bytes; returns `true` on match, `false` on
/// mismatch or unknown algorithm.
pub fn verify(data:&[u8], algorithm:&str, expected:&str) -> bool {
	verify_detailed(data, algorithm, expected) == VerifyOutcome::Match
}

#[cfg(test)]
mod tests {
	use super::*;

	const ABC_SHA256:&str =
		"ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad";

	#[test]
	fn verify_detailed_matches_known_digest() {
		assert_eq!(
			verify_detailed(b"abc", "sha256", ABC_SHA256),
			VerifyOutcome::Match
		);

		assert_eq!(
			verify_detailed(
				b"abc",
				"SHA256",
				&format!("  {}  ", ABC_SHA256.to_uppercase())
			),
			VerifyOutcome::Match
		);

		assert!(verify(b"abc", "sha256", ABC_SHA256));
	}

	#[test]
	fn verify_detailed_distinguishes_mismatch_from_unknown_algorithm() {
		assert_eq!(
			verify_detailed(b"abc", "sha256", "deadbeef"),
			VerifyOutcome::Mismatch
		);

		assert_eq!(
			verify_detailed(b"abc", "sha256", "0".repeat(64).as_str()),
			VerifyOutcome::Mismatch
		);

		assert_eq!(
			verify_detailed(b"abc", "blake3", ABC_SHA256),
			VerifyOutcome::UnknownAlgorithm
		);

		assert!(!verify(b"abc", "blake3", ABC_SHA256));
		assert!(!verify(b"abc", "sha256", "deadbeef"));
	}

	#[test]
	fn all_supported_algorithms_verify() {
		assert_eq!(
			verify_detailed(
				b"123456789",
				"crc32",
				&CRC32Hex(b"123456789")
			),
			VerifyOutcome::Match
		);

		assert_eq!(
			verify_detailed(b"abc", "md5", &MD5Hex(b"abc")),
			VerifyOutcome::Match
		);

		assert_eq!(
			verify_detailed(b"abc", "sha512", &SHA512Hex(b"abc")),
			VerifyOutcome::Match
		);
	}
}
