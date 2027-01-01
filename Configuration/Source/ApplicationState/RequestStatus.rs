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
//! - Does not validate the progress range or state transitions; bounds checking
//!   is done by the state owner when updating.

/// Body of the status record for a tracked request Container row.
#[derive(Debug, Clone)]
pub struct ApplicationStateRequestStatus {
	/// Identifier of the request.
	pub RequestID: String,

	/// Name of the service handling the request.
	pub Service: String,

	/// Unix timestamp when the request started.
	pub StartedAt: u64,

	/// Current lifecycle state.
	pub Status: RequestState,

	/// Fractional progress in `0.0..=1.0`, or `None` when indeterminate.
	pub Progress: Option<f32>,
}

// Kind subject for one tracked request status row.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct RequestStatusKind;

impl Common::Notice::Kind for RequestStatusKind {
	type Body = ApplicationStateRequestStatus;

	type Status = Common::Notice::NoticeStatus::Enum;

	type Authority = String;

	type Rule = Common::Notice::RuleFields;

	type Origin = Common::Notice::OriginFields;

	type Measure = Common::Notice::ContainerMeasure;

	type Context = Common::Notice::ContextFields;

	type Link = Common::Notice::LinkFields;

	type Ability = Common::Notice::AbilityFields;

	type View = Common::Notice::ViewFields;

	type Store = Common::Notice::StoreFields;

	type Layout = Common::Notice::LayoutFields;

	type Wire = Common::Notice::WireFields;

	type Shape = Common::Notice::ShapeFields;

	type Channel = Common::Notice::Channel;

	type Facets = Common::Notice::NoFacets;

	const Name: &'static str = "AirRequestStatus";

	fn Columns() -> &'static [&'static str] {
		&["RequestID", "Service", "StartedAt", "Status", "Progress"]
	}

	fn Validate(_Body: &Self::Body) -> Result<(), String> { Ok(()) }
}

/// Canonical Container row for one tracked request status.
pub type RequestStatusRow = Common::Notice::Container<RequestStatusKind>;

use Common::Notice::Kind;

use crate::ApplicationState::RequestState::ApplicationStateRequestState as RequestState;
