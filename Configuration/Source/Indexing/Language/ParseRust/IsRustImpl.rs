use std::path::PathBuf;
use crate::Indexing::State::CreateState::Contract::SymbolInfo::Struct as SymbolInfo;
use crate::Indexing::State::CreateState::Contract::SymbolKind::Enum as SymbolKind;

/// Return whether the line, after stripping one `pub ` or `unsafe ` prefix,
/// begins with `impl `.
pub fn Fn(line:&str) -> bool {
	// Handle variations: impl, pub impl, unsafe impl
	let trimmed = line.trim();

	let after_keywords = trimmed
		.strip_prefix("pub ")
		.or_else(|| trimmed.strip_prefix("unsafe "))
		.unwrap_or(trimmed);

	after_keywords.starts_with("impl ")
}
