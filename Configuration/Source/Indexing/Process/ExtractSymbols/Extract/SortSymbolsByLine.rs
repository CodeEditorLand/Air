//! # LibraryAir::Indexing::Process::ExtractSymbols::Extract::SortSymbolsByLine: sort symbols in place by ascending line number

/// Sort symbols in place by ascending line number.
pub fn Fn(symbols: &mut Vec<SymbolInfo>) {
	symbols.sort_by(|a, b| a.Body.line.cmp(&b.Body.line));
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
