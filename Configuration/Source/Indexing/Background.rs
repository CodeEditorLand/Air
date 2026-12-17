//! # Air::Indexing::Background: background task management
//!
//! ## What this is
//!
//! The module interface for Air's background indexing tasks; it declares the
//! `StartWatcher` child and holds no definition of its own.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a declaration file; `StartWatcher` owns the
//!   task behaviour.
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod StartWatcher;
