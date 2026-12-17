//! # Air::Logging: structured logging
//!
//! ## What this is
//!
//! Air's structured logging surface: JSON output, request/trace id
//! propagation, thread-local context, size/time rotation with cleanup,
//! sensitive-data redaction and log validation; it declares `ContextLogger`,
//! `LogContext`, `LogManager`, `LogRotationConfig`, `SensitiveDataConfig`,
//! `SensitiveDataFilter` and `StructuredLogEntry` children.
//!
//! ## What it refuses
//!
//! - Unsanitized output: passwords, tokens, secrets and API keys are redacted;
//!   malformed or oversized entries are rejected by validation.
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod ContextLogger;

pub mod LogContext;

pub mod LogManager;

pub mod LogRotationConfig;

pub mod SensitiveDataConfig;

pub mod SensitiveDataFilter;

pub mod StructuredLogEntry;
