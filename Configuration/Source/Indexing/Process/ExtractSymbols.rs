//! # LibraryAir::Indexing::Process::ExtractSymbols: symbol extraction
//!
//! ## Contract
//!
//! - `ExtractSymbols(<FilePath>, <Content>, <Language>) ->
//!   Result<Vec<SymbolInfoRow>>`: decodes content lossily and returns symbols
//!   from `ParseRust` for `rust` or `ParseTypeScript` for `typescript` and
//!   `javascript` (case-insensitive); any other language yields an empty list.
//! - `GroupSymbolsByKind`, `SortSymbolsByLine`, `FilterSymbolsByName`,
//!   `GetSymbolsByKind`, `FindSymbolAtLine`, `FindSymbolsInRange`,
//!   `GetSymbolStatistics`, `ValidateSymbol`, `DeduplicateSymbols`,
//!   `MergeSymbolLists`, `DeduplicateLists`, `CreateSymbolIndex` and
//!   `FindSymbolsMatching`: in-memory helpers over `SymbolInfoRow` lists.
//!
//! ## Limits
//!
//! - `ExtractSymbols` supports only Rust, TypeScript and JavaScript; Python and
//!   Go return an empty list.
//! - `ExtractSymbols` never returns `Err`; invalid UTF-8 bytes are replaced
//!   with U+FFFD before extraction.

#[path = "ExtractSymbols/Extract.rs"]
pub mod Extract;

#[path = "ExtractSymbols/Symbol.rs"]
pub mod Symbol;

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
