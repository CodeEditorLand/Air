/// Return symbols whose line is within `start_line..=end_line`.
pub fn Fn(
	symbols:&[SymbolInfo],

	start_line:u32,

	end_line:u32,
) -> Vec<&SymbolInfo> {
	symbols
		.iter()
		.filter(|s| s.line >= start_line && s.line <= end_line)
		.collect()
}

use std::path::PathBuf;
use crate::Indexing::Language::ParseRust::ExtractRustSymbols::Fn as ExtractRustSymbols;
use crate::Indexing::Language::ParseTypeScript::ExtractTypeScriptSymbols::Fn as ExtractTypeScriptSymbols;
use crate::Indexing::State::CreateState::Contract::SymbolInfo::Struct as SymbolInfo;
use crate::Indexing::State::CreateState::Contract::SymbolKind::Enum as SymbolKind;
use crate::Result;
