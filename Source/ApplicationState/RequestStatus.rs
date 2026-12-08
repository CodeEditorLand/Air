//! # ApplicationState::RequestStatus: one in-flight request
//!
//! ## What this is
//!
//! Tracks a request from the moment it started: which service is handling it,
//! what state it reached, and how far along it is.
//!
//! ## What it refuses
//!
//! - A fabricated progress figure: `Progress` is optional, so an indeterminate
//!   request reports `None` rather than an invented percentage.

use crate::ApplicationState::RequestState::RequestState;

/// Request status tracking
#[derive(Debug, Clone)]
pub struct RequestStatus {
	pub RequestID:String,

	pub Service:String,

	pub StartedAt:u64,

	pub Status:RequestState,

	pub Progress:Option<f32>,
}
