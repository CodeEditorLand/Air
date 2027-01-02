//! # LibraryAir::Indexing::Language::ParseTypeScript::IsTypeScriptInterface: return whether the line, after stripping one `export `, `default ` or `declare ` prefix, begins with `interface `

/// Return whether the line, after stripping one `export `, `default ` or
/// `declare ` prefix, begins with `interface `.
pub fn Fn(line: &str) -> bool {
	let trimmed = line.trim();

	let after_keywords = trimmed
		.strip_prefix("export ")
		.or_else(|| trimmed.strip_prefix("default "))
		.or_else(|| trimmed.strip_prefix("declare "))
		.unwrap_or(trimmed);

	after_keywords.starts_with("interface ")
}

use std::path::PathBuf;

use crate::Indexing::State::CreateState::Contract::{
	SymbolInfo::{
		ContractSymbolInfo as SymbolInfoBody,
		SymbolInfoRow as SymbolInfo,
	},
	SymbolKind::ContractSymbolKind as SymbolKind,
};
