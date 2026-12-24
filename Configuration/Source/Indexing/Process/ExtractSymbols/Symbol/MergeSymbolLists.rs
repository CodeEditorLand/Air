/// Concatenate symbol lists and keep the first symbol for each
/// `(name, line)` pair.
pub fn Fn(symbol_lists:Vec<Vec<SymbolInfo>>) -> Vec<SymbolInfo> {
	let mut merged = Vec::new();

	for symbols in symbol_lists {
		merged.extend(symbols);
	}

	DeduplicateSymbols(merged)
}

use std::path::PathBuf;
use crate::Indexing::Language::ParseRust::ExtractRustSymbols::Fn as ExtractRustSymbols;
use crate::Indexing::Language::ParseTypeScript::ExtractTypeScriptSymbols::Fn as ExtractTypeScriptSymbols;
use crate::Indexing::State::CreateState::Contract::SymbolInfo::Struct as SymbolInfo;
use crate::Indexing::State::CreateState::Contract::SymbolKind::Enum as SymbolKind;
use crate::Result;
use crate::Indexing::Process::ExtractSymbols::Symbol::DeduplicateSymbols::Fn as DeduplicateSymbols;
