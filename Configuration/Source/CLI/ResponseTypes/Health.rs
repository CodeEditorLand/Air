//! # LibraryAir::CLI::ResponseTypes::Health: Health category router
//!
//! ## Contract
//!
//! - Declares the `Health` children of `LibraryAir::CLI::ResponseTypes`:
//!   `StatusResponse`, `ServiceStatus`, `ServiceHealth`,
//!   `HealthCheckResponse`, `ServiceHealthDetail`; each is read from
//!   `ResponseTypes/<Child>.rs`.
//!
//! ## Limits
//!
//! - Declaration file; the leaves own the behavior.

#[path = "StatusResponse.rs"]
pub mod StatusResponse;

#[path = "ServiceStatus.rs"]
pub mod ServiceStatus;

#[path = "ServiceHealth.rs"]
pub mod ServiceHealth;

#[path = "HealthCheckResponse.rs"]
pub mod HealthCheckResponse;

#[path = "ServiceHealthDetail.rs"]
pub mod ServiceHealthDetail;
