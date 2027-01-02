//! # LibraryAir::Indexing::Process::ExtractSymbols::Symbol: symbol validation, deduplication, merging, indexing and matching

#[path = "Symbol/SymbolStatistics.rs"]
pub mod SymbolStatistics;

#[path = "Symbol/ValidateSymbol.rs"]
pub mod ValidateSymbol;

#[path = "Symbol/DeduplicateSymbols.rs"]
pub mod DeduplicateSymbols;

#[path = "Symbol/MergeSymbolLists.rs"]
pub mod MergeSymbolLists;

#[path = "Symbol/DeduplicateLists.rs"]
pub mod DeduplicateLists;

#[path = "Symbol/CreateSymbolIndex.rs"]
pub mod CreateSymbolIndex;

#[path = "Symbol/FindSymbolsMatching.rs"]
pub mod FindSymbolsMatching;
