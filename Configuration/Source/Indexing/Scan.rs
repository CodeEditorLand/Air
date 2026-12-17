//! # Air::Indexing::Scan: scanning for file indexing
//!
//! ## What this is
//!
//! The module interface for Air's directory/file scanning; it declares the
//! `ScanDirectory` and `ScanFile` children and holds no definition of its own.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a declaration file; the scan children own
//!   their filesystem behaviour.
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod ScanDirectory;

pub mod ScanFile;
