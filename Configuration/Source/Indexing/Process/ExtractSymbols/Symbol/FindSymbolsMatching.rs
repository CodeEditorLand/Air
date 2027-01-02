//! # LibraryAir::Indexing::Process::ExtractSymbols::Symbol::FindSymbolsMatching: return symbols matching an optional case-insensitive name substring, kind and inclusive line range

/// Return symbols matching an optional case-insensitive name substring,
/// kind and inclusive line range.
pub fn Fn<'a>(
	symbols: &'a [SymbolInfo],

	name_pattern: Option<&'a str>,

	kind: &Option<SymbolKind>,

	line_range: Option<(u32, u32)>,
) -> Vec<&'a SymbolInfo> {
	let pattern_lower = name_pattern.map(|pattern| pattern.to_lowercase());

	symbols
		.iter()
		.filter(|s| {
			match &pattern_lower {
				Some(pattern) => {
					if !s.Body.name.to_lowercase().contains(pattern.as_str()) {
						return false;
					}
				},

				None => {},
			}

			match kind {
				Some(k) => {
					if s.Body.kind != *k {
						return false;
					}
				},

				None => {},
			}

			match line_range {
				Some((start, end)) => {
					if s.Body.line < start || s.Body.line > end {
						return false;
					}
				},

				_ => {},
			}

			true
		})
		.collect()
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
