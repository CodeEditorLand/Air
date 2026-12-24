//! # LibraryAir::Indexing::Language: language-specific parsing modules
//!
//! ## Contract
//!
//! - `ParseRust` and `ParseTypeScript`: child modules of language-specific
//!   symbol extraction for the indexer.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; `ParseRust` and `ParseTypeScript`
//!   own their language rules.
//!
//! Schema index: this file declares its children and holds no definition of
//! its own.

#[path = "Language/ParseRust.rs"]
pub mod ParseRust;

#[path = "Language/ParseTypeScript.rs"]
pub mod ParseTypeScript;
