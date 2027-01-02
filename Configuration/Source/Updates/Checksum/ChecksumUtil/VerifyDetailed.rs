//! # LibraryAir::Updates::Checksum::ChecksumUtil::VerifyDetailed: verify `data` against an expected hex digest using the named algorithm, distinguishing a mismatch from an unknown algorithm

/// Verify `data` against an expected hex digest using the named algorithm,
/// distinguishing a mismatch from an unknown algorithm.
///
/// Supported algorithms: `sha256`, `sha512`, `md5`, `crc32`.
/// The comparison is case-insensitive hex (whitespace trimmed) and runs in
/// constant time over the digest bytes.
pub fn Fn(data: &[u8], algorithm: &str, expected: &str) -> VerifyOutcome {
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

	let mut Diff: u8 = 0;

	for (A, B) in ActualBytes.iter().zip(ExpectedBytes.iter()) {
		Diff |= A.to_ascii_lowercase() ^ B.to_ascii_lowercase();
	}

	if Diff == 0 { VerifyOutcome::Match } else { VerifyOutcome::Mismatch }
}

use crate::Updates::Checksum::ChecksumUtil::{
	CRC32Hex::Fn as CRC32Hex,
	MD5Hex::Fn as MD5Hex,
	SHA256Hex::Fn as SHA256Hex,
	SHA512Hex::Fn as SHA512Hex,
	VerifyOutcome::ChecksumUtilVerifyOutcome as VerifyOutcome,
};
