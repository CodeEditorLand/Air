//! # LibraryAir::Indexing::Process::ExtractSymbols::Extract::GetSymbolsByKind: return symbols whose kind equals `kind`

/// Return symbols whose kind equals `kind`.
pub fn Fn(symbols: &[SymbolInfo], kind: SymbolKind) -> Vec<&SymbolInfo> {
	symbols.iter().filter(|s| s.Body.kind == kind).collect()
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
