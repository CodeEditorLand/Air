//! # TraceGenerator::Instance: the global generator
//!
//! ## What this is
//!
//! The one trace generator for the process, set once by `Initialize::Fn` and
//! read by `Get::Fn`.
//!
//! ## What it refuses
//!
//! - A second generator: `OnceLock` accepts one write, so sampling cannot be
//!   reconfigured silently behind a running trace.

use std::sync::OnceLock;

use super::TraceGenerator;

pub(crate) static Const:OnceLock<TraceGenerator> = OnceLock::new();
