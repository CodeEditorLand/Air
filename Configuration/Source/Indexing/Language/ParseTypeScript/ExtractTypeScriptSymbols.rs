//! # LibraryAir::Indexing::Language::ParseTypeScript::ExtractTypeScriptSymbols: record one symbol per matching line of TypeScript/JavaScript source, skipping comment lines

/// Record one symbol per matching line of TypeScript/JavaScript source,
/// skipping comment lines.
pub fn Fn(content: &str, file_path: &PathBuf) -> Vec<SymbolInfo> {
	let mut symbols = Vec::new();

	let lines: Vec<&str> = content.lines().collect();

	for (line_idx, line) in lines.iter().enumerate() {
		let line_content = line.trim();

		// Skip comments
		if line_content.starts_with("//")
			|| line_content.starts_with("/*")
			|| line_content.starts_with("*")
		{
			continue;
		}

		// Extract symbols from this line
		symbols.extend(ExtractTypeScriptSymbolsFromLine(
			line_content,
			line_idx as u32 + 1,
			line,
			file_path,
		));
	}

	symbols
}

use std::path::PathBuf;

use crate::Indexing::{
	Language::ParseTypeScript::ExtractTypeScriptSymbolsFromLine::Fn as ExtractTypeScriptSymbolsFromLine,
	State::CreateState::Contract::{
		SymbolInfo::{
			ContractSymbolInfo as SymbolInfoBody,
			SymbolInfoRow as SymbolInfo,
		},
		SymbolKind::ContractSymbolKind as SymbolKind,
	},
};
