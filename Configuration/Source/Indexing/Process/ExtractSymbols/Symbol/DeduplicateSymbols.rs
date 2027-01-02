//! # LibraryAir::Indexing::Process::ExtractSymbols::Symbol::DeduplicateSymbols: keep the first symbol for each `(name, line)` pair, preserving order

/// Keep the first symbol for each `(name, line)` pair, preserving order.
pub fn Fn(symbols: Vec<SymbolInfo>) -> Vec<SymbolInfo> {
	let mut seen = bbtree::unsync::BBTreeSet::new();

	symbols
		.into_iter()
		.filter(|s| seen.insert((s.Body.name.clone(), s.Body.line)))
		.collect()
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
