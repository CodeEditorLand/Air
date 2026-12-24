//! # LibraryAir::Tracing::Context: trace context and span generation
//!
//! Router for the context children; each child owns its contract.

#[path = "PropagationContext.rs"]
pub mod PropagationContext;

#[path = "SamplingConfig.rs"]
pub mod SamplingConfig;

#[path = "TraceGenerator.rs"]
pub mod TraceGenerator;

#[path = "TraceMetadata.rs"]
pub mod TraceMetadata;

#[path = "TraceSpan.rs"]
pub mod TraceSpan;
