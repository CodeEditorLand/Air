//! # LibraryAir::CLI::ResponseTypes: response schema index
//!
//! ## Contract
//!
//! - `MUST` declare every CLI response type as a child module, one definition
//!   per file; this index owns no definition.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child (`StatusResponse`,
//!   `ServiceStatus`, `ServiceHealth`, `MetricsResponse`, `ServiceMetrics`,
//!   `HealthCheckResponse`, `ServiceHealthDetail`, `ConfigResponse`,
//!   `LogEntry`, `ConnectionInfo`, `DaemonState`) owns its struct or enum.
//!
//! Schema index: `ResponseTypes` declares its child modules.

pub mod StatusResponse;

pub mod ServiceStatus;

pub mod ServiceHealth;

pub mod MetricsResponse;

pub mod ServiceMetrics;

pub mod HealthCheckResponse;

pub mod ServiceHealthDetail;

pub mod ConfigResponse;

pub mod LogEntry;

pub mod ConnectionInfo;

pub mod DaemonState;
