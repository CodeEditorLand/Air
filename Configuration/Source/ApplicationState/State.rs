//! # ApplicationState::State: State category router
//!
//! ## Contract
//!
//! - Declares the `State` children of `ApplicationState`: `ApplicationState`,
//!   `RequestState`, `RequestStatus`, `ServiceStatus`; each is read from
//!   `ApplicationState/<Child>.rs`.
//!
//! ## Limits
//!
//! - Declaration file; the leaves own the behavior.

/// Shared application state.
#[path = "ApplicationState.rs"]
pub mod ApplicationState;

/// Request state enum.
#[path = "RequestState.rs"]
pub mod RequestState;

/// Request status record.
#[path = "RequestStatus.rs"]
pub mod RequestStatus;

/// Service status enum.
#[path = "ServiceStatus.rs"]
pub mod ServiceStatus;
