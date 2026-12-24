//! # LibraryAir::Tracing::TraceGenerator::Methods::Span: span lifecycle

#[path = "Span/CreateSpan.rs"]
pub mod CreateSpan;

#[path = "Span/AddSpanEvent.rs"]
pub mod AddSpanEvent;

#[path = "Span/MarkSpanActive.rs"]
pub mod MarkSpanActive;

#[path = "Span/CompleteSpan.rs"]
pub mod CompleteSpan;

#[path = "Span/AddSpanAttribute.rs"]
pub mod AddSpanAttribute;

#[path = "Span/AddSpanAttributes.rs"]
pub mod AddSpanAttributes;
