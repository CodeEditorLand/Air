/// Sort symbols in place by ascending line number.
pub fn Fn(symbols:&mut Vec<SymbolInfo>) {
	symbols.sort_by(|a, b| a.line.cmp(&b.line));
}

use std::path::PathBuf;

use crate::{
	Indexing::{
		Language::{
			ParseRust::ExtractRustSymbols::Fn as ExtractRustSymbols,
			ParseTypeScript::ExtractTypeScriptSymbols::Fn as ExtractTypeScriptSymbols,
		},
		State::CreateState::Contract::{
			SymbolInfo::ContractSymbolInfo as SymbolInfo,
			SymbolKind::ContractSymbolKind as SymbolKind,
		},
	},
	Result,
};
