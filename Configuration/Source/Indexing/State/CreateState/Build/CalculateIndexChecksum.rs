/// Hash the file count, content-index length, symbol-index length and
/// `last_updated` timestamp with SHA-256, returning lowercase hex.
///
/// # Errors
///
/// Never returns `Err`; the `Result` matches the store call surface.
pub fn Fn(index:&FileIndex) -> Result<String> {

	let checksum_input = format!(
		"{}:{}:{}:{}",

		index.files.len(),

		index.content_index.len(),

		index.symbol_index.len(),

		index.last_updated.timestamp()
	);

	let mut hasher = Sha256::new();

	hasher.update(checksum_input.as_bytes());

	// sha2 0.11: digest output is `hybrid_array::Array` which has no
	// `LowerHex` impl; `hex::encode` is the 1:1 replacement.
	Ok(hex::encode(hasher.finalize()))
}

use sha2::{Digest, Sha256};

use crate::Result;

use super::super::Contract::FileIndex::Struct as FileIndex;
