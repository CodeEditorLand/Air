//! # Air::Indexing::State: file indexer state management
//!
//! ## What this is
//!
//! The module interface for the File Indexer's state; it declares
//! `CreateState` (creation/initialization) and `UpdateState` (modification)
//! and holds no definition of its own.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a declaration file; the children own their
//!   operations.
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod CreateState;

pub mod UpdateState;
