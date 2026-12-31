#[path = "SymbolStatistics/ImplDisplay.rs"]
pub mod ImplDisplay;

/// Total and per-kind counts of a symbol list.
#[derive(Debug, Clone)]
pub struct SymbolSymbolStatistics {
	/// Total number of symbols counted.
	pub total:usize,

	/// Number of symbols per kind.
	pub by_kind:BBTreeMap<SymbolKind, usize>,
}

use std::path::PathBuf;

use crate::{
	Indexing::{
		Language::{
			ParseRust::ExtractRustSymbols::Fn as ExtractRustSymbols,
			ParseTypeScript::ExtractTypeScriptSymbols::Fn as ExtractTypeScriptSymbols,
		},
		State::CreateState::Contract::{
			SymbolInfo::ContractSymbolInfo as SymbolInfo,
			SymbolKind::ContractSymbolKind as SymbolKind,
		},
	},
	Result,
};

use bbtree::unsync::BBTreeMap;
