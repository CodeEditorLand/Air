use std::path::PathBuf;
use crate::Indexing::Language::ParseRust::ExtractRustSymbols::Fn as ExtractRustSymbols;
use crate::Indexing::Language::ParseTypeScript::ExtractTypeScriptSymbols::Fn as ExtractTypeScriptSymbols;
use crate::Indexing::State::CreateState::Contract::SymbolInfo::Struct as SymbolInfo;
use crate::Indexing::State::CreateState::Contract::SymbolKind::Enum as SymbolKind;
use crate::Result;

/// Return symbols whose name contains `pattern` case-insensitively.
pub fn Fn<'a>(
	symbols:&'a [SymbolInfo],

	pattern:&str,
) -> Vec<&'a SymbolInfo> {
	symbols
		.iter()
		.filter(|s| s.name.to_lowercase().contains(&pattern.to_lowercase()))
		.collect()
}
