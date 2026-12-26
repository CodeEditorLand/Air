/// SHA-256 hex digest of `data`.
pub fn Fn(data:&[u8]) -> String {

	let mut h = Sha256::new();

	h.update(data);

	hex::encode(h.finalize())
}

use sha2::{Digest, Sha256, Sha512};
