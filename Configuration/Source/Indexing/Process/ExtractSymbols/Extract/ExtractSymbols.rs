//! # LibraryAir::Indexing::Process::ExtractSymbols::Extract::ExtractSymbols: return symbols extracted from `content` for `rust`, `typescript` or `javascript` (case-insensitive), or an empty list for any other language

/// Return symbols extracted from `content` for `rust`, `typescript` or
/// `javascript` (case-insensitive), or an empty list for any other language.
///
/// # Errors
///
/// Never returns `Err`; the `Result` matches the service call surface.
pub async fn Fn(
	file_path: &PathBuf,

	content: &[u8],

	language: &str,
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

use std::path::PathBuf;

use crate::{
	Indexing::{
		Language::{
			ParseRust::ExtractRustSymbols::Fn as ExtractRustSymbols,
			ParseTypeScript::ExtractTypeScriptSymbols::Fn as ExtractTypeScriptSymbols,
		},
		State::CreateState::Contract::{
			SymbolInfo::{
				ContractSymbolInfo as SymbolInfoBody,
				SymbolInfoRow as SymbolInfo,
			},
			SymbolKind::ContractSymbolKind as SymbolKind,
		},
	},
	Result,
};
