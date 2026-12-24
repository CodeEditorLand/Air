use std::path::PathBuf;
use crate::Indexing::Language::ParseRust::ExtractRustSymbols::Fn as ExtractRustSymbols;
use crate::Indexing::Language::ParseTypeScript::ExtractTypeScriptSymbols::Fn as ExtractTypeScriptSymbols;
use crate::Indexing::State::CreateState::Contract::SymbolInfo::Struct as SymbolInfo;
use crate::Indexing::State::CreateState::Contract::SymbolKind::Enum as SymbolKind;
use crate::Result;
use crate::Indexing::Process::ExtractSymbols::Symbol::DeduplicateSymbols::Fn as DeduplicateSymbols;

/// Deduplicate each symbol list independently by `(name, line)`.
pub fn Fn(
	symbol_lists:Vec<Vec<SymbolInfo>>,
) -> Vec<Vec<SymbolInfo>> {
	symbol_lists.into_iter().map(|list| DeduplicateSymbols(list)).collect()
}
