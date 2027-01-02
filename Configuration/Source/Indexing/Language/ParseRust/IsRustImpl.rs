//! # LibraryAir::Indexing::Language::ParseRust::IsRustImpl: return whether the line, after stripping one `pub ` or `unsafe ` prefix, begins with `impl `

/// Return whether the line, after stripping one `pub ` or `unsafe ` prefix,
/// begins with `impl `.
pub fn Fn(line: &str) -> bool {
	// Handle variations: impl, pub impl, unsafe impl
	let trimmed = line.trim();

	let after_keywords = trimmed
		.strip_prefix("pub ")
		.or_else(|| trimmed.strip_prefix("unsafe "))
		.unwrap_or(trimmed);

	after_keywords.starts_with("impl ")
}

use std::path::PathBuf;

use crate::Indexing::State::CreateState::Contract::{
	SymbolInfo::{
		ContractSymbolInfo as SymbolInfoBody,
		SymbolInfoRow as SymbolInfo,
	},
	SymbolKind::ContractSymbolKind as SymbolKind,
};
