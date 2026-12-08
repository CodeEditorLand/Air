//! # ApplicationState::RequestState: where a tracked request stands
//!
//! ## What this is
//!
//! The five states a request moves through: pending, in progress, completed,
//! failed, and cancelled.
//!
//! ## What it refuses
//!
//! - A bare failure: the `Failed` variant carries its reason, so nothing can
//!   record that a request failed without saying why.

/// Request state enum
#[derive(Debug, Clone)]
pub enum RequestState {
	Pending,

	InProgress,

	Completed,

	Failed(String),

	Cancelled,
}
