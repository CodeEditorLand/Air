//! # LibraryAir::Indexing::Process::ExtractSymbols: symbol extraction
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

#[path = "ExtractSymbols/Extract.rs"]
pub mod Extract;

#[path = "ExtractSymbols/Symbol.rs"]
pub mod Symbol;

use std::path::PathBuf;

use crate::Indexing::Language::ParseRust::ExtractRustSymbols::Fn as ExtractRustSymbols;
use crate::Indexing::Language::ParseTypeScript::ExtractTypeScriptSymbols::Fn as ExtractTypeScriptSymbols;
use crate::Indexing::State::CreateState::Contract::SymbolInfo::Struct as SymbolInfo;
use crate::Indexing::State::CreateState::Contract::SymbolKind::Enum as SymbolKind;
use crate::Result;
