//! # LibraryAir::Indexing::Process::ExtractSymbols::Symbol::CreateSymbolIndex: map each lowercased symbol name to the indices of symbols carrying it, in input order

/// Map each lowercased symbol name to the indices of symbols carrying it,
/// in input order.
pub fn Fn(symbols: &[SymbolInfo]) -> BBTreeMap<String, Vec<usize>> {
	let mut index = BBTreeMap::new();

	for (idx, symbol) in symbols.iter().enumerate() {
		index
			.entry(symbol.Body.name.to_lowercase())
			.or_insert_with(Vec::new)
			.push(idx);
	}

	index
}

use std::path::PathBuf;

use bbtree::unsync::BBTreeMap;

use crate::{
	Indexing::{
		Language::{
			ParseRust::ExtractRustSymbols::Fn as ExtractRustSymbols,
			ParseTypeScript::ExtractTypeScriptSymbols::Fn as ExtractTypeScriptSymbols,
		},
		State::CreateState::Contract::{
			SymbolInfo::{
				ContractSymbolInfo as SymbolInfoBody,
				SymbolInfoRow as SymbolInfo,
			},
			SymbolKind::ContractSymbolKind as SymbolKind,
		},
	},
	Result,
};
