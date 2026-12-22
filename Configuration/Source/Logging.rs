//! # LibraryAir::Logging: structured logging
//!
//! ## Contract
//!
//! - `ContextLogger`, `LogContext`, `LogManager`, `LogRotationConfig`,
//!   `SensitiveDataConfig`, `SensitiveDataFilter` and `StructuredLogEntry`:
//!   child modules of Air's logging surface (JSON output, request/trace
//!   context, rotation, redaction and log validation).
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the child modules own their
//!   behaviour.
//!
//! Schema index: this file declares its children and holds no definition of
//! its own.

pub mod ContextLogger;

pub mod LogContext;

pub mod LogManager;

pub mod LogRotationConfig;

pub mod SensitiveDataConfig;

pub mod SensitiveDataFilter;

pub mod StructuredLogEntry;
