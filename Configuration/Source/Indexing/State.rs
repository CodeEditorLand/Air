//! # State Module
//!
//! ## File: Indexing/State/mod.rs
//!
//! ## Role in Air Architecture
//!
//! Provides state management for the File Indexer service, including
//! creation and update operations for index structures.
//!
//! ## Modules
//!
//! - `CreateState` - State structure creation and initialization
//! - `UpdateState` - State modification and update operations
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod CreateState;

pub mod UpdateState;
