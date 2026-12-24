//! # ApplicationState::Connections: Connections category router
//!
//! ## Contract
//!
//! - Declares the `Connections` children of `ApplicationState`:
//!   `ConnectionHealthReport`, `ConnectionInfo`, `ConnectionType`,
//!   `PerformanceMetrics`, `ResourceUsage`; each is read from
//!   `ApplicationState/<Child>.rs`.
//!
//! ## Limits
//!
//! - Declaration file; the leaves own the behavior.

/// Connection health snapshot.
#[path = "ConnectionHealthReport.rs"]
pub mod ConnectionHealthReport;

/// Connection record.
#[path = "ConnectionInfo.rs"]
pub mod ConnectionInfo;

/// Peer kind enum.
#[path = "ConnectionType.rs"]
pub mod ConnectionType;

/// Performance counters.
#[path = "PerformanceMetrics.rs"]
pub mod PerformanceMetrics;

/// Resource usage sample.
#[path = "ResourceUsage.rs"]
pub mod ResourceUsage;
