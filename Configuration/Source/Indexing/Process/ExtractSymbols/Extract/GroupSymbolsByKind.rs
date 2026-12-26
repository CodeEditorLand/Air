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

use std::path::PathBuf;

use crate::{
	Indexing::{
		Language::{
			ParseRust::ExtractRustSymbols::Fn as ExtractRustSymbols,
			ParseTypeScript::ExtractTypeScriptSymbols::Fn as ExtractTypeScriptSymbols,
		},
		State::CreateState::Contract::{
			SymbolInfo::Struct as SymbolInfo,
			SymbolKind::Enum as SymbolKind,
		},
	},
	Result,
};
