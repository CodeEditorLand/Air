//! # Air::Tracing: OpenTelemetry-compatible tracing
//!
//! ## What this is
//!
//! The module interface for distributed tracing (sampling, span management,
//! propagation contexts, per-operation statistics); it declares the
//! `PropagationContext`, `SamplingConfig`, `SpanEvent`, `SpanStatus`,
//! `TraceGenerator`, `TraceMetadata`, `TraceSpan`, `TraceStatistics` and
//! `TraceStatus` children and holds no definition of its own.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a declaration file; the trace children own
//!   their behaviour.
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
