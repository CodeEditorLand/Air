//! # LibraryAir::Indexing::Process::ExtractSymbols::Extract::GetSymbolStatistics: statistics over one extracted symbol list

/// Statistics over one extracted symbol list.
pub fn Fn(symbols: &[SymbolInfo]) -> SymbolStatistics {
	let mut stats = SymbolStatisticsBody {
		by_kind: BBTreeMap::new(),

		total: symbols.len(),
	};

	for symbol in symbols {
		*stats.by_kind.entry(symbol.Body.kind.clone()).or_insert(0) += 1;
	}

	stats.Into_Row()
}

use bbtree::unsync::BBTreeMap;

use crate::Indexing::{
	Process::ExtractSymbols::Symbol::SymbolStatistics::{
		SymbolStatisticsRow as SymbolStatistics,
		SymbolSymbolStatistics as SymbolStatisticsBody,
	},
	State::CreateState::Contract::SymbolInfo::{
		ContractSymbolInfo as SymbolInfoBody,
		SymbolInfoRow as SymbolInfo,
	},
};
