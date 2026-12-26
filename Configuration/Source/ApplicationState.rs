//! # ApplicationState: daemon state management
//!
//! ## Contract
//!
//! - Declares `ApplicationState` (the shared state struct),
//!   `ConnectionHealthReport`, `ConnectionInfo`, `ConnectionType`,
//!   `PerformanceMetrics`, `RequestState`, `RequestStatus`, `ResourceUsage` and
//!   `ServiceStatus`.
//! - `MUST` keep every definition in its own child file; this index owns none.
//! - Declares the `ApplicationState` categories `State` (shared state, request
//!   state, request status and service status), `Connections` (connection
//!   health, connection info, connection type, performance metrics and resource
//!   usage); each category router declares its children from
//!   `ApplicationState/<Child>.rs`.
//! - Public re-export contract: `pub use State::*;`, `pub use Connections::*;`
//!   preserve every old path `ApplicationState::<Child>`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; the state children own their
//!   behaviour.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod State;

pub mod Connections;

pub use State::*;

pub use Connections::*;
