//! # LibraryAir::Tracing: distributed tracing module interface
//!
//! ## Contract
//!
//! - Declares the `PropagationContext`, `SamplingConfig`, `SpanEvent`,
//!   `SpanStatus`, `TraceGenerator`, `TraceMetadata`, `TraceSpan`,
//!   `TraceStatistics` and `TraceStatus` children.
//! - `MUST NOT` hold any definition of its own.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the trace children own their
//!   behaviour.
//!
//! ## Categories
//!
//! - `Context` groups `PropagationContext`, `SamplingConfig`, `TraceGenerator`,
//!   `TraceMetadata` and `TraceSpan`.
//! - `Events` groups `SpanEvent`, `SpanStatus`, `TraceStatistics` and
//!   `TraceStatus`.
//!
//! Both categories are public and re-exported at this root, so every original
//! path (`Tracing::<Child>`) remains valid.
//!
//! Schema index: this file declares its category routers and holds no
//! definition of its own.

pub mod Context;

pub mod Events;

pub use Context::*;

pub use Events::*;
