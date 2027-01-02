//! # LibraryAir::Indexing::State::CreateState::Build::CreateSymbolInfo: build a `SymbolInfoRow` from its fields without validation

/// Build a `SymbolInfoRow` from its fields without validation.
pub fn Fn(
	name: String,

	kind: SymbolKind,

	line: u32,

	column: u32,

	full_path: String,
) -> SymbolInfo {
	SymbolInfoBody { column, full_path, kind, line, name }.Into_Row()
}

use super::super::Contract::{
	SymbolInfo::{
		ContractSymbolInfo as SymbolInfoBody,
		SymbolInfoRow as SymbolInfo,
	},
	SymbolKind::ContractSymbolKind as SymbolKind,
};
