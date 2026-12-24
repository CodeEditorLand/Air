//! # LibraryAir::CLI::ResponseTypes::Operations: Operations category router
//!
//! ## Contract
//!
//! - Declares the `Operations` children of `LibraryAir::CLI::ResponseTypes`:
//!   `MetricsResponse`, `ServiceMetrics`, `ConfigResponse`, `LogEntry`,
//!   `ConnectionInfo`, `DaemonState`; each is read from
//!   `ResponseTypes/<Child>.rs`.
//!
//! ## Limits
//!
//! - Declaration file; the leaves own the behavior.

#[path = "MetricsResponse.rs"]
pub mod MetricsResponse;

#[path = "ServiceMetrics.rs"]
pub mod ServiceMetrics;

#[path = "ConfigResponse.rs"]
pub mod ConfigResponse;

#[path = "LogEntry.rs"]
pub mod LogEntry;

#[path = "ConnectionInfo.rs"]
pub mod ConnectionInfo;

#[path = "DaemonState.rs"]
pub mod DaemonState;
