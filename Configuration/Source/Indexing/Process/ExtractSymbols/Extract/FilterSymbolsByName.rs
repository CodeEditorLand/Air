//! # LibraryAir::Indexing::Process::ExtractSymbols::Extract::FilterSymbolsByName: return symbols whose name contains `pattern` case-insensitively

/// Return symbols whose name contains `pattern` case-insensitively.
pub fn Fn<'a>(symbols: &'a [SymbolInfo], pattern: &str) -> Vec<&'a SymbolInfo> {
	symbols
		.iter()
		.filter(|s| {
			s.Body.name.to_lowercase().contains(&pattern.to_lowercase())
		})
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
