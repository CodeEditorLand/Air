//! # LibraryAir::Indexing::Process::ExtractSymbols::Extract: symbol extraction, grouping, search and statistics

#[path = "Extract/ExtractSymbols.rs"]
pub mod ExtractSymbols;

#[path = "Extract/GroupSymbolsByKind.rs"]
pub mod GroupSymbolsByKind;

#[path = "Extract/SortSymbolsByLine.rs"]
pub mod SortSymbolsByLine;

#[path = "Extract/FilterSymbolsByName.rs"]
pub mod FilterSymbolsByName;

#[path = "Extract/GetSymbolsByKind.rs"]
pub mod GetSymbolsByKind;

#[path = "Extract/FindSymbolAtLine.rs"]
pub mod FindSymbolAtLine;

#[path = "Extract/FindSymbolsInRange.rs"]
pub mod FindSymbolsInRange;

#[path = "Extract/GetSymbolStatistics.rs"]
pub mod GetSymbolStatistics;
