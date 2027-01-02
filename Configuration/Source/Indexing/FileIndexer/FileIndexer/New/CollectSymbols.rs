//! # Indexing::FileIndexer::FileIndexer::New::CollectSymbols: collect at most `max_results` symbols whose name contains `query` case-insensitively from `index.symbol_index`

/// Collect at most `max_results` symbols whose name contains `query`
/// case-insensitively from `index.symbol_index`.
///
/// `max_results` of 0 returns an empty list; the bound is checked before each
/// push so the result never exceeds it.
pub fn Fn(index: &FileIndex, query: &str, max_results: u32) -> Vec<SymbolInfo> {
	let limit = max_results as usize;

	let mut results: Vec<SymbolInfo> = Vec::new();

	if limit == 0 {
		return results;
	}

	let query_lower = query.to_lowercase();

	for (symbol_name, locations) in &index.Body.symbol_index {
		if results.len() >= limit {
			break;
		}

		if symbol_name.to_lowercase().contains(&query_lower) {
			for loc in locations {
				if results.len() >= limit {
					break;
				}

				results.push(loc.Body.symbol.clone());
			}
		}
	}

	results
}

use crate::Indexing::State::CreateState::Contract::{
	FileIndex::{
		ContractFileIndex as FileIndexBody,
		FileIndexRow as FileIndex,
	},
	SymbolInfo::{
		ContractSymbolInfo as SymbolInfoBody,
		SymbolInfoRow as SymbolInfo,
	},
};
