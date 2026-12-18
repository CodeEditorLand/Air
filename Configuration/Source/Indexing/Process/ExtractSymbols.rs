//! # Air::Indexing::Process::ExtractSymbols: symbol extraction
//!
//! ## What this is
//!
//! Extracts functions, classes, structs, enums, traits and modules from file
//! content per language (Rust, TypeScript/JavaScript, Python, Go) for
//! Outline View and Go to Symbol, with line/column and kind; pure and safe
//! to call from parallel indexing tasks.
//!
//! ## What it refuses
//!
//! - Parse errors: returns an empty vector rather than failing so indexing
//!   continues for other languages; no code is executed and no `eval` is used.

use std::path::PathBuf;

use crate::{
	Indexing::{
		Language::{
			ParseRust::ExtractRustSymbols,
			ParseTypeScript::ExtractTypeScriptSymbols,
		},
		State::CreateState::{SymbolInfo, SymbolKind},
	},
	Result,
};

/// Extract symbols from code for VSCode Outline View and Go to Symbol
///
/// Supports multiple programming languages:
/// - Rust: struct, impl, fn, mod, enum, trait, type
/// - TypeScript/JavaScript: class, interface, function, const, let, var
/// - Python: class, def
/// - Go: type, func, struct, interface
pub async fn ExtractSymbols(
	file_path:&PathBuf,

	content:&[u8],

	language:&str,
) -> Result<Vec<SymbolInfo>> {
	let content_str = String::from_utf8_lossy(content);

	let mut symbols = Vec::new();

	if language.eq_ignore_ascii_case("rust") {
		symbols.extend(ExtractRustSymbols(&content_str, file_path));
	} else if language.eq_ignore_ascii_case("typescript")
		|| language.eq_ignore_ascii_case("javascript")
	{
		symbols.extend(ExtractTypeScriptSymbols(&content_str, file_path));
	}

	Ok(symbols)
}

/// Group symbols by kind for organization
pub fn GroupSymbolsByKind(
	symbols:&[SymbolInfo],
) -> std::collections::HashMap<SymbolKind, Vec<&SymbolInfo>> {
	let mut grouped = std::collections::HashMap::new();

	for symbol in symbols {
		grouped
			.entry(symbol.kind.clone())
			.or_insert_with(Vec::new)
			.push(symbol);
	}

	grouped
}

/// Sort symbols by line number
pub fn SortSymbolsByLine(symbols:&mut Vec<SymbolInfo>) {
	symbols.sort_by(|a, b| a.line.cmp(&b.line));
}

/// Filter symbols by name pattern
pub fn FilterSymbolsByName<'a>(
	symbols:&'a [SymbolInfo],

	pattern:&str,
) -> Vec<&'a SymbolInfo> {
	let pattern_lower = pattern.to_lowercase();

	symbols
		.iter()
		.filter(|s| s.name.to_lowercase().contains(&pattern_lower))
		.collect()
}

/// Get symbols of a specific kind
pub fn GetSymbolsByKind(
	symbols:&[SymbolInfo],

	kind:SymbolKind,
) -> Vec<&SymbolInfo> {
	symbols.iter().filter(|s| s.kind == kind).collect()
}

/// Find symbol at specific line
pub fn FindSymbolAtLine(
	symbols:&[SymbolInfo],

	line:u32,
) -> Option<&SymbolInfo> {
	symbols.iter().find(|s| s.line == line)
}

/// Find symbols in line range
pub fn FindSymbolsInRange(
	symbols:&[SymbolInfo],

	start_line:u32,

	end_line:u32,
) -> Vec<&SymbolInfo> {
	symbols
		.iter()
		.filter(|s| s.line >= start_line && s.line <= end_line)
		.collect()
}

/// Create symbol summary statistics
pub fn GetSymbolStatistics(symbols:&[SymbolInfo]) -> SymbolStatistics {
	let mut stats = SymbolStatistics {
		total:symbols.len(),

		by_kind:std::collections::HashMap::new(),
	};

	for symbol in symbols {
		*stats.by_kind.entry(symbol.kind.clone()).or_insert(0) += 1;
	}

	stats
}

/// Symbol statistics
#[derive(Debug, Clone)]
pub struct SymbolStatistics {
	pub total:usize,

	pub by_kind:std::collections::HashMap<SymbolKind, usize>,
}

impl std::fmt::Display for SymbolStatistics {
	fn fmt(&self, f:&mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		write!(f, "Total symbols: {}", self.total)?;

		for (kind, count) in &self.by_kind {
			write!(f, ", {:?}: {}", kind, count)?;
		}

		Ok(())
	}
}

/// Validate symbol information
pub fn ValidateSymbol(symbol:&SymbolInfo) -> bool {
	!symbol.name.is_empty() && symbol.line > 0 && !symbol.full_path.is_empty()
}

/// Deduplicate symbols by name and line
pub fn DeduplicateSymbols(symbols:Vec<SymbolInfo>) -> Vec<SymbolInfo> {
	let mut seen = std::collections::HashSet::new();

	symbols
		.into_iter()
		.filter(|s| seen.insert((s.name.clone(), s.line)))
		.collect()
}

/// Merge symbol lists from multiple files
pub fn MergeSymbolLists(symbol_lists:Vec<Vec<SymbolInfo>>) -> Vec<SymbolInfo> {
	let mut merged = Vec::new();

	for symbols in symbol_lists {
		merged.extend(symbols);
	}

	DeduplicateSymbols(merged)
}

/// Deduplicate multiple symbol lists
pub fn DeduplicateLists(
	symbol_lists:Vec<Vec<SymbolInfo>>,
) -> Vec<Vec<SymbolInfo>> {
	symbol_lists.into_iter().map(|list| DeduplicateSymbols(list)).collect()
}

/// Create a symbol search index (name -> symbols)
pub fn CreateSymbolIndex(
	symbols:&[SymbolInfo],
) -> std::collections::HashMap<String, Vec<usize>> {
	let mut index = std::collections::HashMap::new();

	for (idx, symbol) in symbols.iter().enumerate() {
		index
			.entry(symbol.name.to_lowercase())
			.or_insert_with(Vec::new)
			.push(idx);
	}

	index
}

/// Find symbols matching multiple criteria
pub fn FindSymbolsMatching<'a>(
	symbols:&'a [SymbolInfo],

	name_pattern:Option<&'a str>,

	kind:&Option<SymbolKind>,

	line_range:Option<(u32, u32)>,
) -> Vec<&'a SymbolInfo> {
	let pattern_lower = name_pattern.map(|pattern| pattern.to_lowercase());

	symbols
		.iter()
		.filter(|s| {
			match &pattern_lower {
				Some(pattern) => {
					if !s.name.to_lowercase().contains(pattern.as_str()) {
						return false;
					}
				},

				None => {},
			}

			match kind {
				Some(k) => {
					if s.kind != *k {
						return false;
					}
				},

				None => {},
			}

			match line_range {
				Some((start, end)) => {
					if s.line < start || s.line > end {
						return false;
					}
				},

				_ => {},
			}

			true
		})
		.collect()
}
