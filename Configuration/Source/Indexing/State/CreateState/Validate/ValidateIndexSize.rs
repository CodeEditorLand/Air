/// Refuse an index with more than 1,000,000 files or 10,000,000 symbols
/// counted from `file_symbols`.
///
/// # Errors
///
/// Returns `AirError::Internal` when either count exceeds its limit.
pub fn Fn(index:&FileIndex) -> Result<()> {
	const MaxIndexedFiles:usize = 1_000_000;

	const MaxSymbols:usize = 10_000_000;

	if index.files.len() > MaxIndexedFiles {
		return Err(AirError::Internal(format!(
			"Index exceeds maximum file count: {} > {}",
			index.files.len(),
			MaxIndexedFiles
		)));
	}

	let total_symbols:usize =
		index.file_symbols.values().map(|v| v.len()).sum();

	if total_symbols > MaxSymbols {
		return Err(AirError::Internal(format!(
			"Index exceeds maximum symbol count: {} > {}",
			total_symbols, MaxSymbols
		)));
	}

	Ok(())
}

use crate::{AirError, Result};
use super::super::Contract::FileIndex::ContractFileIndex as FileIndex;
