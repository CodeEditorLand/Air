use std::path::PathBuf;
use crate::Indexing::Language::ParseRust::ExtractRustSymbols::Fn as ExtractRustSymbols;
use crate::Indexing::Language::ParseTypeScript::ExtractTypeScriptSymbols::Fn as ExtractTypeScriptSymbols;
use crate::Indexing::State::CreateState::Contract::SymbolInfo::Struct as SymbolInfo;
use crate::Indexing::State::CreateState::Contract::SymbolKind::Enum as SymbolKind;
use crate::Result;

/// Return symbols whose kind equals `kind`.
pub fn Fn(
	symbols:&[SymbolInfo],

	kind:SymbolKind,
) -> Vec<&SymbolInfo> {
	symbols.iter().filter(|s| s.kind == kind).collect()
}
