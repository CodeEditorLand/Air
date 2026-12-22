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
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod PropagationContext;

pub mod SamplingConfig;

pub mod SpanEvent;

pub mod SpanStatus;

pub mod TraceGenerator;

pub mod TraceMetadata;

pub mod TraceSpan;

pub mod TraceStatistics;

pub mod TraceStatus;
