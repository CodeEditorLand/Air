//! # ApplicationState::ServiceStatus: where a managed service stands
//!
//! ## What this is
//!
//! Starting, running, stopping, stopped, and the error case, for a service Air
//! supervises.
//!
//! ## What it refuses
//!
//! - An unexplained error: `Error` carries the reason, so a service that
//!   stopped because it broke is distinguishable from one that stopped on
//!   purpose.

use serde::{Deserialize, Serialize};

/// Service status enum
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ServiceStatus {
	Starting,

	Running,

	Stopping,

	Stopped,

	Error(String),
}
