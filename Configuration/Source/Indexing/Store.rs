//! # Air::Indexing::Store: storage for file indexing
//!
//! ## What this is
//!
//! The module interface for Air's index storage; it declares the
//! `StoreEntry`, `QueryIndex` and `UpdateIndex` children and holds no
//! definition of its own.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a declaration file; the store children own
//!   persistence and query behaviour.
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod StoreEntry;

pub mod QueryIndex;

pub mod UpdateIndex;
