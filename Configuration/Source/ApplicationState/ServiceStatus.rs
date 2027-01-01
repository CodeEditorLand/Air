//! # ApplicationState::ServiceStatus: where a managed service stands
//!
//! ## Contract
//!
//! - `Enum { Starting, Running, Stopping, Stopped, Error(String) }`: the states
//!   of a supervised service; `Error` carries the reason.
//! - `MUST` attach a reason to an error: the `Error` variant holds a `String`
//!   (mechanism: enum variant).
//!
//! ## Limits
//!
//! - Carries no transition validation: any variant may be stored at any time.

/// The lifecycle state of a supervised service.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ApplicationStateServiceStatus {

	/// Service is starting up.
	Starting,

	/// Service is running.
	Running,

	/// Service is shutting down.
	Stopping,

	/// Service stopped on purpose.
	Stopped,

	/// Service stopped with the given error reason.
	Error(String),
}

use serde::{Deserialize, Serialize};
