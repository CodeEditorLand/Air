//! # Air::Indexing::Language: language-specific parsing modules
//!
//! ## What this is
//!
//! The module interface for language-specific parsing in indexing; it declares
//! the `ParseRust` and `ParseTypeScript` children and holds no definition of
//! its own.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a declaration file; each parser owns its
//!   language rules.
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod ParseRust;

pub mod ParseTypeScript;
