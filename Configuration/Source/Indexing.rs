//! # Air::Indexing: file indexing and search service
//!
//! ## What this is
//!
//! Air's file indexing, search and content-analysis surface (compatible with
//! VS Code's search service): `State`, `Scan`, `Process`, `Language`, `Store`,
//! `Watch`, `Background`, `FileIndexer` and `IndexResult` children supporting
//! outline symbols, go-to-symbol, content/name search and workspace search.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a declaration file; `FileIndexer` and the
//!   scan/store children own their behaviour.
//! Schema index: this file declares its children and holds no definition of its
//! own.

// Submodule declarations
pub mod State;

pub mod Scan;

pub mod Process;

pub mod Language;

pub mod Store;

pub mod Watch;

pub mod Background;

// Inline-extracted item files
pub mod FileIndexer;

pub mod IndexResult;
