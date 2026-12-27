/// SHA-256 hex digest of `data`.
pub fn Fn(data:&[u8]) -> String {
	Hosted::Digest::Bytes::Fn(data)
}

use sha2::{Digest, Sha256, Sha512};
