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
use crate::Indexing::Language::ParseRust::ExtractRustSymbols::Fn as ExtractRustSymbols;
use crate::Indexing::Language::ParseTypeScript::ExtractTypeScriptSymbols::Fn as ExtractTypeScriptSymbols;
use crate::Indexing::State::CreateState::Contract::SymbolInfo::Struct as SymbolInfo;
use crate::Indexing::State::CreateState::Contract::SymbolKind::Enum as SymbolKind;
use crate::Result;
use crate::Indexing::Process::ExtractSymbols::Symbol::SymbolStatistics::Struct as SymbolStatistics;
use crate::Indexing::Process::ExtractSymbols::Symbol::SymbolStatistics::Struct;
