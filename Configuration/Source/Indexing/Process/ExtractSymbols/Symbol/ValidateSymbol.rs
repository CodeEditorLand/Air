//! # LibraryAir::Indexing::Process::ExtractSymbols::Symbol::ValidateSymbol: return whether the symbol has a non-empty name and full path and a positive line number

/// Return whether the symbol has a non-empty name and full path and a
/// positive line number.
pub fn Fn(symbol: &SymbolInfo) -> bool {
	!symbol.Body.name.is_empty()
		&& symbol.Body.line > 0
		&& !symbol.Body.full_path.is_empty()
}

use std::path::PathBuf;

use crate::{
	Indexing::{
		Language::{
			ParseRust::ExtractRustSymbols::Fn as ExtractRustSymbols,
			ParseTypeScript::ExtractTypeScriptSymbols::Fn as ExtractTypeScriptSymbols,
		},
		State::CreateState::Contract::{
			SymbolInfo::{
				ContractSymbolInfo as SymbolInfoBody,
				SymbolInfoRow as SymbolInfo,
			},
			SymbolKind::ContractSymbolKind as SymbolKind,
		},
	},
	Result,
};
