/// Outcome of comparing a digest against an expected value.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Enum {

	/// The computed digest equals the expected hex digest.
	Match,

	/// The algorithm is known but the digest differs (or its length differs).
	Mismatch,

	/// The algorithm name is not one of `sha256`, `sha512`, `md5`, `crc32`.
	UnknownAlgorithm,
}

use sha2::{Digest, Sha256, Sha512};
