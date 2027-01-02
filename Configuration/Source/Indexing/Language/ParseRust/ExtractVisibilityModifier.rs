//! # LibraryAir::Indexing::Language::ParseRust::ExtractVisibilityModifier: return the visibility prefix (`pub`, `pub(crate)`, `pub(super)` or `pub(in <path>)`) when the line starts with one

/// Return the visibility prefix (`pub`, `pub(crate)`, `pub(super)` or
/// `pub(in <path>)`) when the line starts with one.
pub fn Fn(line: &str) -> Option<&str> {
	let trimmed = line.trim();

	if trimmed.starts_with("pub ") {
		Some("pub")
	} else if trimmed.starts_with("pub(crate) ") {
		Some("pub(crate)")
	} else if trimmed.starts_with("pub(super) ") {
		Some("pub(super)")
	} else if trimmed.starts_with("pub(in ") {
		// Extract the path part
		let rest = trimmed.strip_prefix("pub(in ").unwrap_or("");

		let path = rest.split(')').next().unwrap_or("");

		if !path.is_empty() {
			Some(&trimmed[0..trimmed.find(')').unwrap_or(trimmed.len()) + 1])
		} else {
			None
		}
	} else {
		None
	}
}

use std::path::PathBuf;

use crate::Indexing::State::CreateState::Contract::{
	SymbolInfo::{
		ContractSymbolInfo as SymbolInfoBody,
		SymbolInfoRow as SymbolInfo,
	},
	SymbolKind::ContractSymbolKind as SymbolKind,
};
