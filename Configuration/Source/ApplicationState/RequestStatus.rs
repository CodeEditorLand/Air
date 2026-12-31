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
//! - Classification: internal runtime status row; `RequestStatusKind` binds the
//!   body and `RequestStatusRow = Common::Notice::Container<RequestStatusKind>`
//!   is the canonical Container row (NoticeID RequestID).
//!
//! - Does not validate the progress range or state transitions; bounds checking
//!   is done by the state owner when updating.

/// Body of the status record for a tracked request Container row.
#[derive(Debug, Clone)]
pub struct ApplicationStateRequestStatus {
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

/// Kind subject for one tracked request status row.
Common::Notice::Define_Notice_Kind!(RequestStatusKind, "AirRequestStatus", ApplicationStateRequestStatus, Columns = ["RequestID", "Service", "StartedAt", "Status", "Progress"]);

/// Canonical Container row for one tracked request status.
pub type RequestStatusRow = Common::Notice::Container<RequestStatusKind>;

use crate::ApplicationState::RequestState::ApplicationStateRequestState as RequestState;
