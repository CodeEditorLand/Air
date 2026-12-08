//! # Distributed Tracing Module
//!
//! OpenTelemetry-compatible tracing with sampling, span management,
//! propagation contexts, and per-operation statistics.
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
