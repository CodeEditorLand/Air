//! # LibraryAir::Indexing::Process::ExtractSymbols::Symbol::MergeSymbolLists: concatenate symbol lists and keep the first symbol for each `(name, line)` pair

/// Concatenate symbol lists and keep the first symbol for each
/// `(name, line)` pair.
pub fn Fn(symbol_lists: Vec<Vec<SymbolInfo>>) -> Vec<SymbolInfo> {
	let mut merged = Vec::new();

	for symbols in symbol_lists {
		merged.extend(symbols);
	}

	DeduplicateSymbols(merged)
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
