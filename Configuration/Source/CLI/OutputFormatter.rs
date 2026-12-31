//! # LibraryAir::CLI::OutputFormatter: render status and metrics text
//!
//! ## Contract
//!
//! - `FormatStatus(<Response>, <Verbose>, <JSON>) -> <Text>`: renders a
//!   `StatusResponse` as pretty JSON when `<JSON>`, a boxed detailed view when
//!   `<Verbose>`, and a compact list otherwise; a `serde_json` failure falls
//!   back to `{}`.
//! - `FormatMetrics(<Response>, <JSON>) -> <Text>`: renders a `MetricsResponse`
//!   as pretty JSON when `<JSON>`, a boxed summary otherwise; a `serde_json`
//!   failure falls back to `{}`.
//! - `MUST NOT` panic when JSON serialization fails; the fallback string is
//!   `{}` (mechanism: `unwrap_or_else`).
//!
//! ## Limits
//!
//! - Formatting is pure string construction; callers own printing and I/O.
//!
//! Because: the help text is clap's, generated from `CLI::Verb`; this module
//! renders only the responses the handler receives.

// =============================================================================
// Output Formatting
// =============================================================================

#[path = "OutputFormatter/Format.rs"]
pub mod Format;

#[path = "OutputFormatter/Format2.rs"]
pub mod Format2;

/// Namespace for CLI response and help formatters; holds no state.
pub struct CLIOutputFormatter;

use crate::CLI::ResponseTypes::{
	MetricsResponse::ResponseTypesMetricsResponse as MetricsResponse,
	ServiceHealth::ResponseTypesServiceHealth as ServiceHealth,
	StatusResponse::ResponseTypesStatusResponse as StatusResponse,
};
