//! # LibraryAir::Indexing::Language::ParseRust::IsRustFunction: return whether the line, after stripping one `pub `, `pub(crate) `, `unsafe ` or `async ` prefix, begins with `fn `

/// Return whether the line, after stripping one `pub `, `pub(crate) `,
/// `unsafe ` or `async ` prefix, begins with `fn `.
pub fn Fn(line: &str) -> bool {
	let trimmed = line.trim();

	let after_keywords = trimmed
		.strip_prefix("pub ")
		.or_else(|| trimmed.strip_prefix("pub(crate) "))
		.or_else(|| trimmed.strip_prefix("unsafe "))
		.or_else(|| trimmed.strip_prefix("async "))
		.unwrap_or(trimmed);

	after_keywords.starts_with("fn ")
}

use std::path::PathBuf;

use crate::Indexing::State::CreateState::Contract::{
	SymbolInfo::{
		ContractSymbolInfo as SymbolInfoBody,
		SymbolInfoRow as SymbolInfo,
	},
	SymbolKind::ContractSymbolKind as SymbolKind,
};
