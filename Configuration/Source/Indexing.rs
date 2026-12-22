//! # LibraryAir::Indexing: file indexing and search service
//!
//! ## Contract
//!
//! - `State`, `Scan`, `Process`, `Language`, `Store`, `Watch`, `Background`,
//!   `FileIndexer` and `IndexResult`: child modules of Air's file indexing,
//!   search and content-analysis surface, supporting outline symbols,
//!   go-to-symbol, content/name search and workspace search.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; `FileIndexer` and the scan/store
//!   children own their behaviour.
//!
//! Schema index: this file declares its children and holds no definition of
//! its own.

pub mod State;

pub mod Scan;

pub mod Process;

pub mod Language;

pub mod Store;

pub mod Watch;

pub mod Background;

pub mod FileIndexer;

pub mod IndexResult;
