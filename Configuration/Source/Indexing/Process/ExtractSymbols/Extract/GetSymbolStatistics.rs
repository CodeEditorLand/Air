use std::path::PathBuf;
use crate::Indexing::Language::ParseRust::ExtractRustSymbols::Fn as ExtractRustSymbols;
use crate::Indexing::Language::ParseTypeScript::ExtractTypeScriptSymbols::Fn as ExtractTypeScriptSymbols;
use crate::Indexing::State::CreateState::Contract::SymbolInfo::Struct as SymbolInfo;
use crate::Indexing::State::CreateState::Contract::SymbolKind::Enum as SymbolKind;
use crate::Result;
use crate::Indexing::Process::ExtractSymbols::Symbol::SymbolStatistics::Struct as SymbolStatistics;

/// Count the total and per-kind occurrences of `symbols`.
pub fn Fn(symbols:&[SymbolInfo]) -> SymbolStatistics {
	let mut stats = SymbolStatistics {
		by_kind:std::collections::HashMap::new(),

		total:symbols.len(),
	};

	for symbol in symbols {
		*stats.by_kind.entry(symbol.kind.clone()).or_insert(0) += 1;
	}

	stats
}
