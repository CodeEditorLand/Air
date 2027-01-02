//! # LibraryAir::Indexing::Process::ExtractSymbols::Extract::GroupSymbolsByKind: group symbols by kind, preserving input order within each kind

/// Group symbols by kind, preserving input order within each kind.
pub fn Fn(symbols: &[SymbolInfo]) -> BBTreeMap<SymbolKind, Vec<&SymbolInfo>> {
	let mut grouped = BBTreeMap::new();

	for symbol in symbols {
		grouped
			.entry(symbol.Body.kind.clone())
			.or_insert_with(Vec::new)
			.push(symbol);
	}

	grouped
}

use std::path::PathBuf;

use bbtree::unsync::BBTreeMap;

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
