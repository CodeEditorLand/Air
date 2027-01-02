//! # LibraryAir::Indexing::Process::ExtractSymbols::Symbol::SymbolStatistics: total and per-kind counts of a symbol list

#[path = "SymbolStatistics/ImplDisplay.rs"]
pub mod ImplDisplay;

/// Total and per-kind counts of a symbol list.
#[derive(Debug, Clone)]
pub struct SymbolSymbolStatistics {
	/// Total number of symbols counted.
	pub total: usize,

	/// Number of symbols per kind.
	pub by_kind: BBTreeMap<SymbolKind, usize>,
}

/// Validates one symbol statistics row body.
fn Validate_SymbolStatistics(
	_Body: &SymbolSymbolStatistics,
) -> Result<(), String> {
	Ok(())
}

// Kind subject for one symbol statistics row.
Common::Define_Notice_Kind!(
	SymbolStatisticsKind,
	"AirIndexingSymbolStatistics",
	SymbolSymbolStatistics,
	Columns = ["total", "by_kind"],
	Validate = Validate_SymbolStatistics
);

/// Canonical Container row for one symbol statistics snapshot.
pub type SymbolStatisticsRow = Common::Notice::Container<SymbolStatisticsKind>;

impl SymbolSymbolStatistics {
	/// Stable NoticeID for one symbol statistics row.
	pub fn Notice_ID(&self) -> String {
		String::from("AirIndexingSymbolStatistics:Symbols")
	}

	/// Converts this body into its canonical Container row.
	pub fn Into_Row(self) -> SymbolStatisticsRow {
		SymbolStatisticsRow::From_Body(self.Notice_ID(), self)
	}
}

use std::path::PathBuf;

use bbtree::unsync::BBTreeMap;

use crate::Indexing::{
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
};
