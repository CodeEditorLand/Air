/// Return the lowercase hex SHA-256 digest of `content`.
pub fn Fn(content:&[u8]) -> String {

	let mut hasher = Sha256::new();

	hasher.update(content);

	// sha2 0.11 moved `Digest::finalize()` to `hybrid_array::Array`, which has
	// no `LowerHex` impl (the old `GenericArray` did). `hex::encode` over the
	// byte output is the drop-in replacement - same lowercase hex string,
	// same length. `hex` is already a workspace dependency of Air.
	use sha2::{Digest, Sha256};

	hex::encode(hasher.finalize())
}
