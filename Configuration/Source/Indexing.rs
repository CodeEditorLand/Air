//! # LibraryAir::Indexing: file indexing and search service
//!
//! ## Contract
//!
//! - `State`, `Scan`, `Process`, `Language`, `Store`, `Watch`, `Background`,
//!   `FileIndexer` and `IndexResult`: child modules of Air's file indexing,
//!   search and content-analysis surface, supporting outline symbols,
//!   go-to-symbol, content/name search and workspace search.
//! - Declares the `Core` category (`State`, `Scan`, `Process`, `Language`,
//!   `Store`, `FileIndexer`) and the `Runtime` category (`Watch`, `Background`,
//!   `IndexResult`); each category router declares its children from
//!   `Indexing/<Child>.rs`.
//! - Public re-export contract: `pub use Core::*;`, `pub use Runtime::*;`
//!   preserve every old path `Indexing::<Child>`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; `FileIndexer` and the scan/store
//!   children own their behaviour.
//!
//! Schema index: this file declares its category routers and holds no
//! definition of its own.

pub mod Core;

pub mod Runtime;

pub use Core::*;

pub use Runtime::*;

#[cfg(test)]
mod Test;
