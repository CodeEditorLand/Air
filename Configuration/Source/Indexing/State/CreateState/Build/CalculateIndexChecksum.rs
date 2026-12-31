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

	Ok(Hosted::Digest::Bytes::Fn(checksum_input.as_bytes()))
}

use crate::Result;
use super::super::Contract::FileIndex::ContractFileIndex as FileIndex;
