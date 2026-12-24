/// Return whether the line, after stripping one `export `, `default `,
/// `declare ` or `async ` prefix, begins with `function `.
pub fn Fn(line:&str) -> bool {
	let trimmed = line.trim();

	let after_keywords = trimmed
		.strip_prefix("export ")
		.or_else(|| trimmed.strip_prefix("default "))
		.or_else(|| trimmed.strip_prefix("declare "))
		.or_else(|| trimmed.strip_prefix("async "))
		.unwrap_or(trimmed);

	after_keywords.starts_with("function ")
}

use std::path::PathBuf;
use crate::Indexing::State::CreateState::Contract::SymbolInfo::Struct as SymbolInfo;
use crate::Indexing::State::CreateState::Contract::SymbolKind::Enum as SymbolKind;
