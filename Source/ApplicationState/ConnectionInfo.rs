//! # ApplicationState::ConnectionInfo: one live connection
//!
//! ## What this is
//!
//! What Air knows about a connected client: its identifiers, the protocol
//! version it speaks, when it last proved it was alive, and which kind of peer
//! it is.
//!
//! ## What it refuses
//!
//! - A liveness claim without evidence: `LastHeartbeat` and `IsActive` travel
//!   with the record, so a connection cannot be called live without the
//!   timestamp that justifies it.

use serde::{Deserialize, Serialize};

use crate::ApplicationState::ConnectionType::ConnectionType;

/// Connection information for Mountain clients
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConnectionInfo {
	#[serde(rename = "ConnectionId")]
	pub ConnectionID:String,

	#[serde(rename = "ClientId")]
	pub ClientID:String,

	pub ClientVersion:String,

	pub ProtocolVersion:u32,

	pub LastHeartbeat:u64,

	pub IsActive:bool,

	pub ConnectionType:ConnectionType,
}
