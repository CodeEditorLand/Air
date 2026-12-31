/// Count the total and per-kind occurrences of `symbols`.
pub fn Fn(symbols:&[SymbolInfo]) -> SymbolStatistics {
	let mut stats = SymbolStatistics {
		by_kind:BBTreeMap::new(),

		total:symbols.len(),
	};

	for symbol in symbols {
		*stats.by_kind.entry(symbol.kind.clone()).or_insert(0) += 1;
	}

	stats
}

use std::path::PathBuf;

use crate::{
	Indexing::{
		Language::{
			ParseRust::ExtractRustSymbols::Fn as ExtractRustSymbols,
			ParseTypeScript::ExtractTypeScriptSymbols::Fn as ExtractTypeScriptSymbols,
		},
		Process::ExtractSymbols::Symbol::SymbolStatistics::SymbolSymbolStatistics as SymbolStatistics,
		State::CreateState::Contract::{
			SymbolInfo::ContractSymbolInfo as SymbolInfo,
			SymbolKind::ContractSymbolKind as SymbolKind,
		},
	},
	Result,
};

use bbtree::unsync::BBTreeMap;
