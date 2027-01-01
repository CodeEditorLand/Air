//! # LibraryAir::Indexing::Language::ParseTypeScript: TS/JS symbol extraction
//!
//! ## Contract
//!
//! - `ExtractTypeScriptSymbols(<Content>, <FilePath>) -> Vec<SymbolInfoRow>`:
//!   scans lines, skipping comment lines, and records a symbol for lines
//!   beginning with `class `, `interface `, `type `, `enum `, `function `,
//!   `const `, `let `, `var ` or `namespace `, and for any line containing
//!   `=>`, with 1-based line, keyword or arrow column and kind.
//! - `IsTypeScriptClass`, `IsTypeScriptInterface`, `IsTypeScriptFunction`:
//!   keyword checks after stripping one `export `, `default `, `declare ` or
//!   `async ` prefix; the class check rejects lines containing ` extends `.
//! - `ExtractExportModifier(<Line>) -> Option<&str>`: returns `Some("export")`
//!   when the line starts with `export `.
//! - `ExtractTypeAnnotation(<Line>) -> Option<String>`: returns the trimmed
//!   text after the first `:` up to the first `=`, `{`, `;` or `,`.
//! - `ExtractGenericParameters(<Line>) -> Vec<String>`: splits the text between
//!   the first `<` and the last `>` on commas; returns an empty list for
//!   malformed input (no pair, or the last `>` before the first `<`).
//!
//! ## Limits
//!
//! - Line-based: it parses no nested declarations, and extraction does not
//!   strip `export`/`declare` prefixes, so an exported declaration is not
//!   matched by `ExtractTypeScriptSymbols`.
//! - The arrow branch can record a name such as `const f` and can duplicate the
//!   symbol the `const`/`let`/`var` branch records for the same line.
//! - `ExtractExportModifier` tests `export ` first, so every exported line
//!   returns `Some("export")` and the `export default`/`export type`/etc.
//!   branches are unreachable.

#[path = "ParseTypeScript/ExtractTypeScriptSymbols.rs"]
pub mod ExtractTypeScriptSymbols;

#[path = "ParseTypeScript/ExtractTypeScriptSymbolsFromLine.rs"]
pub mod ExtractTypeScriptSymbolsFromLine;

#[path = "ParseTypeScript/IsTypeScriptClass.rs"]
pub mod IsTypeScriptClass;

#[path = "ParseTypeScript/IsTypeScriptInterface.rs"]
pub mod IsTypeScriptInterface;

#[path = "ParseTypeScript/IsTypeScriptFunction.rs"]
pub mod IsTypeScriptFunction;

#[path = "ParseTypeScript/ExtractExportModifier.rs"]
pub mod ExtractExportModifier;

#[path = "ParseTypeScript/ExtractTypeAnnotation.rs"]
pub mod ExtractTypeAnnotation;

#[path = "ParseTypeScript/ExtractGenericParameters.rs"]
pub mod ExtractGenericParameters;

use std::path::PathBuf;

use crate::Indexing::State::CreateState::Contract::{
	SymbolInfo::{
		ContractSymbolInfo as SymbolInfoBody,
		SymbolInfoRow as SymbolInfo,
	},
	SymbolKind::ContractSymbolKind as SymbolKind,
};
