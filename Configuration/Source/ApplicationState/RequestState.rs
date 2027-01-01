//! # ApplicationState::RequestState: where a tracked request stands
//!
//! ## Contract
//!
//! - `Enum { Pending, InProgress, Completed, Failed(String), Cancelled }`: the
//!   five states of a tracked request; `Failed` carries its reason.
//! - `MUST` attach a reason to a failure: the `Failed` variant holds a `String`
//!   (mechanism: enum variant).
//!
//! ## Limits
//!
//! - Carries no transition validation: any variant may be stored at any time.
//! - Does not derive `PartialEq`, `Serialize` or `Deserialize`.

/// The lifecycle state of a tracked request.
#[derive(Debug, Clone)]
pub enum ApplicationStateRequestState {

	/// Request accepted but not started.
	Pending,

	/// Request currently running.
	InProgress,

	/// Request finished successfully.
	Completed,

	/// Request failed with the given reason.
	Failed(String),

	/// Request was cancelled before completion.
	Cancelled,
}
