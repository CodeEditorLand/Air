//! # LibraryAir::Indexing::Process::ExtractSymbols::Symbol::DeduplicateLists: deduplicate each symbol list independently by `(name, line)`

/// Deduplicate each symbol list independently by `(name, line)`.
pub fn Fn(symbol_lists: Vec<Vec<SymbolInfo>>) -> Vec<Vec<SymbolInfo>> {
	symbol_lists.into_iter().map(|list| DeduplicateSymbols(list)).collect()
}

use std::path::PathBuf;

use crate::{
	Indexing::{
		Language::{
			ParseRust::ExtractRustSymbols::Fn as ExtractRustSymbols,
			ParseTypeScript::ExtractTypeScriptSymbols::Fn as ExtractTypeScriptSymbols,
		},
		Process::ExtractSymbols::Symbol::DeduplicateSymbols::Fn as DeduplicateSymbols,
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
