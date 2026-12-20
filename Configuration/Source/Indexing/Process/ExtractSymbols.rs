//! # Air::Indexing::Process::ExtractSymbols: symbol extraction
//!
//! ## Contract
//!
//! - `ExtractSymbols(<FilePath>, <Content>, <Language>) ->
//!   Result<Vec<SymbolInfo>>`: decodes content lossily and returns symbols from
//!   `ParseRust` for `rust` or `ParseTypeScript` for `typescript` and
//!   `javascript` (case-insensitive); any other language yields an empty list.
//! - `GroupSymbolsByKind`, `SortSymbolsByLine`, `FilterSymbolsByName`,
//!   `GetSymbolsByKind`, `FindSymbolAtLine`, `FindSymbolsInRange`,
//!   `GetSymbolStatistics`, `ValidateSymbol`, `DeduplicateSymbols`,
//!   `MergeSymbolLists`, `DeduplicateLists`, `CreateSymbolIndex` and
//!   `FindSymbolsMatching`: in-memory helpers over `SymbolInfo` lists.
//!
//! ## Limits
//!
//! - `ExtractSymbols` supports only Rust, TypeScript and JavaScript; Python and
//!   Go return an empty list.
//! - `ExtractSymbols` never returns `Err`; invalid UTF-8 bytes are replaced
//!   with U+FFFD before extraction.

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

/// Return symbols extracted from `content` for `rust`, `typescript` or
/// `javascript` (case-insensitive), or an empty list for any other language.
///
/// # Errors
///
/// Never returns `Err`; the `Result` matches the service call surface.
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

/// Group symbols by kind, preserving input order within each kind.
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

/// Sort symbols in place by ascending line number.
pub fn SortSymbolsByLine(symbols:&mut Vec<SymbolInfo>) {

	symbols.sort_by(|a, b| a.line.cmp(&b.line));
}

/// Return symbols whose name contains `pattern` case-insensitively.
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

/// Return symbols whose kind equals `kind`.
pub fn GetSymbolsByKind(
	symbols:&[SymbolInfo],

	kind:SymbolKind,
) -> Vec<&SymbolInfo> {

	symbols.iter().filter(|s| s.kind == kind).collect()
}

/// Return the first symbol on `line`, if any.
pub fn FindSymbolAtLine(
	symbols:&[SymbolInfo],

	line:u32,
) -> Option<&SymbolInfo> {

	symbols.iter().find(|s| s.line == line)
}

/// Return symbols whose line is within `start_line..=end_line`.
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

/// Count the total and per-kind occurrences of `symbols`.
pub fn GetSymbolStatistics(symbols:&[SymbolInfo]) -> SymbolStatistics {

	let mut stats = SymbolStatistics {
		by_kind:std::collections::HashMap::new(),

		total:symbols.len(),
	};

	for symbol in symbols {
		*stats.by_kind.entry(symbol.kind.clone()).or_insert(0) += 1;
	}

	stats
}

/// Total and per-kind counts of a symbol list.
#[derive(Debug, Clone)]
pub struct SymbolStatistics {

	/// Total number of symbols counted.
	pub total:usize,

	/// Number of symbols per kind.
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

/// Return whether the symbol has a non-empty name and full path and a
/// positive line number.
pub fn ValidateSymbol(symbol:&SymbolInfo) -> bool {

	!symbol.name.is_empty() && symbol.line > 0 && !symbol.full_path.is_empty()
}

/// Keep the first symbol for each `(name, line)` pair, preserving order.
pub fn DeduplicateSymbols(symbols:Vec<SymbolInfo>) -> Vec<SymbolInfo> {

	let mut seen = std::collections::HashSet::new();

	symbols
		.into_iter()
		.filter(|s| seen.insert((s.name.clone(), s.line)))
		.collect()
}

/// Concatenate symbol lists and keep the first symbol for each
/// `(name, line)` pair.
pub fn MergeSymbolLists(symbol_lists:Vec<Vec<SymbolInfo>>) -> Vec<SymbolInfo> {

	let mut merged = Vec::new();

	for symbols in symbol_lists {
		merged.extend(symbols);
	}

	DeduplicateSymbols(merged)
}

/// Deduplicate each symbol list independently by `(name, line)`.
pub fn DeduplicateLists(
	symbol_lists:Vec<Vec<SymbolInfo>>,
) -> Vec<Vec<SymbolInfo>> {

	symbol_lists.into_iter().map(|list| DeduplicateSymbols(list)).collect()
}

/// Map each lowercased symbol name to the indices of symbols carrying it,
/// in input order.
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

/// Return symbols matching an optional case-insensitive name substring,
/// kind and inclusive line range.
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
