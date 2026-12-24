#[path = "SymbolStatistics/ImplDisplay.rs"]
pub mod ImplDisplay;

/// Total and per-kind counts of a symbol list.
#[derive(Debug, Clone)]
pub struct Struct {
	/// Total number of symbols counted.
	pub total:usize,

	/// Number of symbols per kind.
	pub by_kind:std::collections::HashMap<SymbolKind, usize>,
}

use std::path::PathBuf;
use crate::Indexing::Language::ParseRust::ExtractRustSymbols::Fn as ExtractRustSymbols;
use crate::Indexing::Language::ParseTypeScript::ExtractTypeScriptSymbols::Fn as ExtractTypeScriptSymbols;
use crate::Indexing::State::CreateState::Contract::SymbolInfo::Struct as SymbolInfo;
use crate::Indexing::State::CreateState::Contract::SymbolKind::Enum as SymbolKind;
use crate::Result;
