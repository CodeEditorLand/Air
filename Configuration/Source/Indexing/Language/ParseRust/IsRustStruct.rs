//! # LibraryAir::Indexing::Language::ParseRust::IsRustStruct: return whether the line, after stripping one `pub `, `unsafe ` or `pub(crate) ` prefix, begins with `struct `

/// Return whether the line, after stripping one `pub `, `unsafe ` or
/// `pub(crate) ` prefix, begins with `struct `.
pub fn Fn(line: &str) -> bool {
	let trimmed = line.trim();

	let after_keywords = trimmed
		.strip_prefix("pub ")
		.or_else(|| trimmed.strip_prefix("unsafe "))
		.or_else(|| trimmed.strip_prefix("pub(crate) "))
		.unwrap_or(trimmed);

	after_keywords.starts_with("struct ")
}

use std::path::PathBuf;

use crate::Indexing::State::CreateState::Contract::{
	SymbolInfo::{
		ContractSymbolInfo as SymbolInfoBody,
		SymbolInfoRow as SymbolInfo,
	},
	SymbolKind::ContractSymbolKind as SymbolKind,
};
