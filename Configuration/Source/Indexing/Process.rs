//! # LibraryAir::Indexing::Process: content processing and symbol extraction
//!
//! ## Contract
//!
//! - `ProcessContent` (encoding, MIME, tokenization) and `ExtractSymbols`
//!   (line-based symbol extraction): child modules for indexing content
//!   processing.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; `ProcessContent` and
//!   `ExtractSymbols` own their processing rules.
//!
//! Schema index: this file declares its children and holds no definition of
//! its own.

#[path = "Process/ProcessContent.rs"]
pub mod ProcessContent;

#[path = "Process/ExtractSymbols.rs"]
pub mod ExtractSymbols;
