//! # ApplicationState::RequestStatus: one in-flight request
//!
//! ## Contract
//!
//! - `Struct { RequestID, Service, StartedAt, Status, Progress }`: identity,
//!   handling service, start timestamp, current state and optional progress.
//! - `MUST` keep indeterminate progress as `None`: `Progress` is `Option<f32>`,
//!   so no percentage has to be invented (mechanism: type).
//!
//! ## Limits
//!
//! - Does not validate the progress range or state transitions; bounds checking
//!   is done by the state owner when updating.

/// Status record for a tracked request.
#[derive(Debug, Clone)]
pub struct Struct {

	/// Identifier of the request.
	pub RequestID:String,

	/// Name of the service handling the request.
	pub Service:String,

	/// Unix timestamp when the request started.
	pub StartedAt:u64,

	/// Current lifecycle state.
	pub Status:RequestState,

	/// Fractional progress in `0.0..=1.0`, or `None` when indeterminate.
	pub Progress:Option<f32>,
}

use crate::ApplicationState::RequestState::Enum as RequestState;
