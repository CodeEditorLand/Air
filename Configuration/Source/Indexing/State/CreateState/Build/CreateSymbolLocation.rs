//! # LibraryAir::Indexing::State::CreateState::Build::CreateSymbolLocation: build a `SymbolLocationRow` from its fields

/// Build a `SymbolLocationRow` from its fields.
pub fn Fn(file_path: PathBuf, line: u32, symbol: SymbolInfo) -> SymbolLocation {
	SymbolLocationBody { file_path, line, symbol }.Into_Row()
}

use std::path::PathBuf;

use super::super::Contract::{
	SymbolInfo::{
		ContractSymbolInfo as SymbolInfoBody,
		SymbolInfoRow as SymbolInfo,
	},
	SymbolLocation::{
		ContractSymbolLocation as SymbolLocationBody,
		SymbolLocationRow as SymbolLocation,
	},
};
