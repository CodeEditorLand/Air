use std::path::PathBuf;
use crate::Indexing::Language::ParseRust::ExtractRustSymbols::Fn as ExtractRustSymbols;
use crate::Indexing::Language::ParseTypeScript::ExtractTypeScriptSymbols::Fn as ExtractTypeScriptSymbols;
use crate::Indexing::State::CreateState::Contract::SymbolInfo::Struct as SymbolInfo;
use crate::Indexing::State::CreateState::Contract::SymbolKind::Enum as SymbolKind;
use crate::Result;

/// Keep the first symbol for each `(name, line)` pair, preserving order.
pub fn Fn(symbols:Vec<SymbolInfo>) -> Vec<SymbolInfo> {
	let mut seen = std::collections::HashSet::new();

	symbols
		.into_iter()
		.filter(|s| seen.insert((s.name.clone(), s.line)))
		.collect()
}
