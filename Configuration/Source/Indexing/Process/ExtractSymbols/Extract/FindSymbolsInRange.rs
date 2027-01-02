//! # LibraryAir::Indexing::Process::ExtractSymbols::Extract::FindSymbolsInRange: return symbols whose line is within `start_line..=end_line`

/// Return symbols whose line is within `start_line..=end_line`.
pub fn Fn(
	symbols: &[SymbolInfo],

	start_line: u32,

	end_line: u32,
) -> Vec<&SymbolInfo> {
	symbols
		.iter()
		.filter(|s| s.Body.line >= start_line && s.Body.line <= end_line)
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
