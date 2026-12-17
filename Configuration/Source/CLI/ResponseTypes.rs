//! # crate::CLI::ResponseTypes: schema index
//!
//! ## What this is
//!
//! Declares the children of this module. Every definition lives in its own
//! file beside this one; the index holds none of them.
//!
//! ## What it refuses
//!
//! - A definition at the index: each one has its own address, so this file
//!   cannot become a second home for any of them.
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
