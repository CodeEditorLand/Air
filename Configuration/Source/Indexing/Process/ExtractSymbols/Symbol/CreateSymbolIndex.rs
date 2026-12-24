/// Map each lowercased symbol name to the indices of symbols carrying it,
/// in input order.
pub fn Fn(
	symbols:&[SymbolInfo],
) -> std::collections::HashMap<String, Vec<usize>> {
	let mut index = std::collections::HashMap::new();

	for (idx, symbol) in symbols.iter().enumerate() {
		index
			.entry(symbol.name.to_lowercase())
			.or_insert_with(Vec::new)
			.push(idx);
	}

	index
}

use std::path::PathBuf;
use crate::Indexing::Language::ParseRust::ExtractRustSymbols::Fn as ExtractRustSymbols;
use crate::Indexing::Language::ParseTypeScript::ExtractTypeScriptSymbols::Fn as ExtractTypeScriptSymbols;
use crate::Indexing::State::CreateState::Contract::SymbolInfo::Struct as SymbolInfo;
use crate::Indexing::State::CreateState::Contract::SymbolKind::Enum as SymbolKind;
use crate::Result;
