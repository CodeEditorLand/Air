//! # LibraryAir::Indexing::Language::ParseRust: Rust symbol extraction
//!
//! ## Contract
//!
//! - `ExtractRustSymbols(<Content>, <FilePath>) -> Vec<SymbolInfoRow>`: scans
//!   lines, skipping comment lines, and records a symbol for each line that
//!   begins with `struct `, `impl `, `fn `, `mod `, `enum `, `trait `, `type `,
//!   `const ` (without `=`) or `static `, with 1-based line, keyword column and
//!   kind.
//! - `IsRustStruct`, `IsRustFunction`, `IsRustImpl`: keyword checks after
//!   stripping one visibility or `unsafe` prefix.
//! - `ExtractVisibilityModifier(<Line>) -> Option<&str>`: returns the
//!   visibility prefix when the line starts with one.
//!
//! ## Limits
//!
//! - Line-based: it parses no nested items and does not match declarations that
//!   begin with a visibility or `async` prefix (for example `pub struct`), and
//!   it never fails: an unmatched line yields no symbol.
//! - `const` is recorded only when the line has no `=`.

#[path = "ParseRust/ExtractRustSymbols.rs"]
pub mod ExtractRustSymbols;

#[path = "ParseRust/ExtractRustSymbolsFromLine.rs"]
pub mod ExtractRustSymbolsFromLine;

#[path = "ParseRust/IsRustStruct.rs"]
pub mod IsRustStruct;

#[path = "ParseRust/IsRustFunction.rs"]
pub mod IsRustFunction;

#[path = "ParseRust/IsRustImpl.rs"]
pub mod IsRustImpl;

#[path = "ParseRust/ExtractVisibilityModifier.rs"]
pub mod ExtractVisibilityModifier;

use std::path::PathBuf;

use crate::Indexing::State::CreateState::Contract::{
	SymbolInfo::{
		ContractSymbolInfo as SymbolInfoBody,
		SymbolInfoRow as SymbolInfo,
	},
	SymbolKind::ContractSymbolKind as SymbolKind,
};
