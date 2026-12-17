//! # Air::Indexing::Watch: file watching for indexing
//!
//! ## What this is
//!
//! The module interface for Air's file-watching functionality; it declares the
//! `WatchFile` child and holds no definition of its own.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a declaration file; `WatchFile` owns the
//!   watch behaviour.
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod WatchFile;
