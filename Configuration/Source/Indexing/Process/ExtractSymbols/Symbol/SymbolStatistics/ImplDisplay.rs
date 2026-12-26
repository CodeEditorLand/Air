impl std::fmt::Display for Struct {

	fn fmt(&self, f:&mut std::fmt::Formatter<'_>) -> std::fmt::Result {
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
			Struct as SymbolStatistics,
			Struct,
		},
		State::CreateState::Contract::{
			SymbolInfo::Struct as SymbolInfo,
			SymbolKind::Enum as SymbolKind,
		},
	},
	Result,
};
