//! # LibraryAir::Binary::MetricsExport: metrics text export

//! ## Contract
//!
//! - `HandleMetricsRequest`: export collector metrics as Prometheus text with
//!   `catch_unwind` containment.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the child owns the export.

#[path = "MetricsExport/HandleMetricsRequest.rs"]
pub mod HandleMetricsRequest;
