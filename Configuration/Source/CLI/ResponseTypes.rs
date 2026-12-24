//! # LibraryAir::CLI::ResponseTypes: response schema index
//!
//! ## Contract
//!
//! - `MUST` declare every CLI response type as a child module, one definition
//!   per file; this index owns no definition.
//! - Declares the `ResponseTypes` categories `Health` (status response,
//!   service status, service health, health-check response and service health
//!   detail), `Operations` (metrics response, service metrics, config
//!   response, log entry, connection info and daemon state); each category
//!   router declares its children from `ResponseTypes/<Child>.rs`.
//! - Public re-export contract: `pub use Health::*;`, `pub use
//!   Operations::*;` preserve every old path `ResponseTypes::<Child>`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child (`StatusResponse`,
//!   `ServiceStatus`, `ServiceHealth`, `MetricsResponse`, `ServiceMetrics`,
//!   `HealthCheckResponse`, `ServiceHealthDetail`, `ConfigResponse`,
//!   `LogEntry`, `ConnectionInfo`, `DaemonState`) owns its struct or enum.
//!
//! Schema index: `ResponseTypes` declares its child modules.

#[path = "ResponseTypes/Health.rs"]
pub mod Health;

#[path = "ResponseTypes/Operations.rs"]
pub mod Operations;

pub use Health::*;

pub use Operations::*;
