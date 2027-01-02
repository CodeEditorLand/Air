//! # LibraryAir::Indexing::Process::ExtractSymbols::Extract::FindSymbolAtLine: return the first symbol on `line`, if any

/// Return the first symbol on `line`, if any.
pub fn Fn(symbols: &[SymbolInfo], line: u32) -> Option<&SymbolInfo> {
	symbols.iter().find(|s| s.Body.line == line)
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
