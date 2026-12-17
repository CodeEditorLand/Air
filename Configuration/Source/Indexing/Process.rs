//! # Air::Indexing::Process: content processing and symbol extraction
//!
//! ## What this is
//!
//! The module interface for indexing content processing; it declares
//! `ProcessContent` (encoding, MIME, tokenization) and `ExtractSymbols`
//! (symbols from a parsed AST) and holds no definition of its own.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a declaration file; the children own their
//!   processing rules.
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod ProcessContent;

pub mod ExtractSymbols;
