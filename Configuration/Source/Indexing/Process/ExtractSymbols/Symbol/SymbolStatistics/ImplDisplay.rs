//! # LibraryAir::Indexing::Process::ExtractSymbols::Symbol::SymbolStatistics::ImplDisplay: `Display` for `SymbolStatistics`

impl std::fmt::Display for SymbolSymbolStatistics {
	fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		write!(f, "Total symbols: {}", self.total)?;

		for (kind, count) in &self.by_kind {
			write!(f, ", {:?}: {}", kind, count)?;
		}

		Ok(())
	}
}

use std::path::PathBuf;

use crate::{
	Indexing::{
		Language::{
			ParseRust::ExtractRustSymbols::Fn as ExtractRustSymbols,
			ParseTypeScript::ExtractTypeScriptSymbols::Fn as ExtractTypeScriptSymbols,
		},
		Process::ExtractSymbols::Symbol::SymbolStatistics::{
			SymbolSymbolStatistics as SymbolStatistics,
			SymbolSymbolStatistics,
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
