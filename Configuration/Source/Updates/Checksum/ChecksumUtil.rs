//! # LibraryAir::Updates::Checksum::ChecksumUtil: standalone checksum helpers
//!
//! ## Contract
//!
//! - `SHA256Hex(data) -> String`, `SHA512Hex(data) -> String`, `MD5Hex(data) ->
//!   String`, `CRC32Hex(data) -> String`: lowercase hex digests, with CRC-32
//!   zero-padded to 8 digits. `MD5Hex` is upstream update-feed compatibility
//!   only, never a primary or sole integrity gate.
//! - `SHA256File(path) -> Result<String, io::Error>`: reads the file and
//!   returns its SHA-256 hex digest.
//! - `verify_detailed(data, algorithm, expected) -> VerifyOutcome`: compares
//!   `data`'s digest for `sha256`, `sha512`, `crc32` or compatibility `md5`
//!   (case-insensitive name) against `expected` (case-insensitive hex,
//!   trimmed) in constant time over the digest bytes and distinguishes
//!   `Match`, `Mismatch` and `UnknownAlgorithm`.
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
//! - `md5` is accepted only to verify optional upstream feed compatibility
//!   entries; update integrity requires the SHA-256 primary checksum and the
//!   Ed25519/platform signatures verified by `UpdateManager`.

pub mod SHA256Hex;

pub mod SHA512Hex;

pub mod MD5Hex;

pub mod CRC32Hex;

pub mod SHA256File;

pub mod VerifyOutcome;

pub mod VerifyDetailed;

pub mod Verify;

#[cfg(test)]
mod tests {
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
			verify_detailed(b"123456789", "crc32", &CRC32Hex(b"123456789")),

			VerifyOutcome::Match
		);

		assert_eq!(
			verify_detailed(b"abc", "md5", &MD5Hex(b"abc")),

			VerifyOutcome::Match
		);

		assert_eq!(MD5Hex(b"abc"), "900150983cd24fb0d6963f7d28e17f72");

		assert_eq!(
			verify_detailed(b"abc", "md5", "00000000000000000000000000000000"),

			VerifyOutcome::Mismatch
		);

		assert!(!verify(b"abc", "md5", "00000000000000000000000000000000"));

		assert_eq!(
			verify_detailed(b"abc", "sha512", &SHA512Hex(b"abc")),

			VerifyOutcome::Match
		);
	}

	use super::*;

	use crate::Updates::Checksum::ChecksumUtil::{
		CRC32Hex::Fn as CRC32Hex,
		MD5Hex::Fn as MD5Hex,
		SHA512Hex::Fn as SHA512Hex,
		Verify::Fn as verify,
		VerifyDetailed::Fn as verify_detailed,
		VerifyOutcome::ChecksumUtilVerifyOutcome as VerifyOutcome,
	};
}
