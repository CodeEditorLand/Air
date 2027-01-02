//! # LibraryAir::Updates::Checksum::ChecksumUtil::Verify: verify `data` against an expected hex digest using the named algorithm

/// Verify `data` against an expected hex digest using the named algorithm.
/// Supported algorithms: `sha256`, `sha512`, `md5`, `crc32`.
///
/// The comparison is case-insensitive hex (whitespace trimmed) and runs in
/// constant time over the digest bytes; returns `true` on match, `false` on
/// mismatch or unknown algorithm.
pub fn Fn(data: &[u8], algorithm: &str, expected: &str) -> bool {
	verify_detailed(data, algorithm, expected) == VerifyOutcome::Match
}

use crate::Updates::Checksum::ChecksumUtil::{
	VerifyDetailed::Fn as verify_detailed,
	VerifyOutcome::ChecksumUtilVerifyOutcome as VerifyOutcome,
};
