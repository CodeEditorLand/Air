//! # ApplicationState::ConnectionInfo: one live connection
//!
//! ## Contract
//!
//! - `Struct { ConnectionID, ClientID, ClientVersion, ProtocolVersion,
//!   LastHeartbeat, IsActive, ConnectionType }`: identity, protocol version,
//!   last heartbeat timestamp and peer kind of a connected client.
//! - `MUST NOT` claim liveness without its timestamp: `LastHeartbeat` and
//!   `IsActive` travel in the record (mechanism: type).
//!
//! ## Limits
//! - Classification: external wire/API connection snapshot payload (serde
//!   Serialize/Deserialize with ConnectionID/ClientID wire keys) - boundary
//!   payload preserved verbatim, not a Container row.
//!
//! - Holds no liveness logic: `IsActive` is a stored flag and nothing here
//!   refreshes or expires it.
//! - Serde keys `ConnectionID` and `ClientID` match the canonical field names.

/// Connection information for Mountain clients.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ApplicationStateConnectionInfo {
	/// Daemon-assigned connection identifier.
	#[serde(rename = "ConnectionID")]
	pub ConnectionID: String,

	/// Identifier of the client that owns the connection.
	#[serde(rename = "ClientID")]
	pub ClientID: String,

	/// Version string reported by the client.
	pub ClientVersion: String,

	/// Protocol version spoken by the client.
	pub ProtocolVersion: u32,

	/// Unix timestamp of the last heartbeat.
	pub LastHeartbeat: u64,

	/// Whether the connection is currently considered active.
	pub IsActive: bool,

	/// Kind of peer behind the connection.
	pub ConnectionType: ConnectionType,
}

use serde::{Deserialize, Serialize};

use crate::ApplicationState::ConnectionType::ApplicationStateConnectionType as ConnectionType;
