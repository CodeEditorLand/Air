use std::path::PathBuf;
use crate::Indexing::Language::ParseRust::ExtractRustSymbols::Fn as ExtractRustSymbols;
use crate::Indexing::Language::ParseTypeScript::ExtractTypeScriptSymbols::Fn as ExtractTypeScriptSymbols;
use crate::Indexing::State::CreateState::Contract::SymbolInfo::Struct as SymbolInfo;
use crate::Indexing::State::CreateState::Contract::SymbolKind::Enum as SymbolKind;
use crate::Result;

/// Return whether the symbol has a non-empty name and full path and a
/// positive line number.
pub fn Fn(symbol:&SymbolInfo) -> bool {
	!symbol.name.is_empty() && symbol.line > 0 && !symbol.full_path.is_empty()
}
