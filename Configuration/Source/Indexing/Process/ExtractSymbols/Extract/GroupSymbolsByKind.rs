use std::path::PathBuf;
use crate::Indexing::Language::ParseRust::ExtractRustSymbols::Fn as ExtractRustSymbols;
use crate::Indexing::Language::ParseTypeScript::ExtractTypeScriptSymbols::Fn as ExtractTypeScriptSymbols;
use crate::Indexing::State::CreateState::Contract::SymbolInfo::Struct as SymbolInfo;
use crate::Indexing::State::CreateState::Contract::SymbolKind::Enum as SymbolKind;
use crate::Result;

/// Group symbols by kind, preserving input order within each kind.
pub fn Fn(
	symbols:&[SymbolInfo],
) -> std::collections::HashMap<SymbolKind, Vec<&SymbolInfo>> {
	let mut grouped = std::collections::HashMap::new();

	for symbol in symbols {
		grouped
			.entry(symbol.kind.clone())
			.or_insert_with(Vec::new)
			.push(symbol);
	}

	grouped
}
