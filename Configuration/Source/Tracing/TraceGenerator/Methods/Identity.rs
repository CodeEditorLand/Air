//! # LibraryAir::Tracing::TraceGenerator::Methods::Identity: ids and trace context

#[path = "Identity/GenerateTraceID.rs"]
pub mod GenerateTraceID;

#[path = "Identity/GenerateSpanID.rs"]
pub mod GenerateSpanID;

#[path = "Identity/ParseTraceContext.rs"]
pub mod ParseTraceContext;

#[path = "Identity/IsValidID.rs"]
pub mod IsValidID;

#[path = "Identity/IsHexID.rs"]
pub mod IsHexID;
