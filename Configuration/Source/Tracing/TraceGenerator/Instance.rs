//! # Tracing::TraceGenerator::Instance: the global generator
//!
//! ## Contract
//!
//! - `Const`: the process-wide `OnceLock<TraceGenerator>`, written by
//!   `Initialize::Fn` and read by `Get::Fn`.
//! - `MUST NOT` replace a generator once installed; the first write wins
//!   (mechanism: `OnceLock`).
//!
//! ## Limits
//!
//! - Declares only the static; it provides no accessor and performs no
//!   initialisation itself.
//! - A second write is rejected by `OnceLock::set`; callers must check the
//!   result to notice.

/// Process-wide trace generator slot; first `set` wins.
pub(crate) static Const: OnceLock<TraceGenerator> = OnceLock::new();

use std::sync::OnceLock;

use crate::Tracing::TraceGenerator::TracingTraceGenerator as TraceGenerator;
