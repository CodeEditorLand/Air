//! # ApplicationState: daemon state management
//!
//! ## Contract
//!
//! - Declares `ApplicationState` (the shared state struct),
//!   `ConnectionHealthReport`, `ConnectionInfo`, `ConnectionType`,
//!   `PerformanceMetrics`, `RequestState`, `RequestStatus`, `ResourceUsage` and
//!   `ServiceStatus`.
//! - `MUST` keep every definition in its own child file; this index owns none.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the state children own their
//!   behaviour.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

/// Shared application state.
pub mod ApplicationState;

/// Connection health snapshot.
pub mod ConnectionHealthReport;

/// Connection record.
pub mod ConnectionInfo;

/// Peer kind enum.
pub mod ConnectionType;

/// Performance counters.
pub mod PerformanceMetrics;

/// Request state enum.
pub mod RequestState;

/// Request status record.
pub mod RequestStatus;

/// Resource usage sample.
pub mod ResourceUsage;

/// Service status enum.
pub mod ServiceStatus;
