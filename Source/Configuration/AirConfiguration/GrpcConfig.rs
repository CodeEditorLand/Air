//! # AirConfiguration::GrpcConfig: the gRPC listener settings
//!
//! ## What this is
//!
//! The bind address, connection ceiling and related settings for Air's gRPC
//! listener.
//!
//! ## What it refuses
//!
//! - A listener with no address: the bind address is part of the record, so a
//!   gRPC endpoint cannot be configured without saying where it listens.

use serde::{Deserialize, Serialize};

/// gRPC server configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GrpcConfig {
	/// Bind address for gRPC server
	/// Validation: Must be a valid IP:port or hostname:port combination
	/// Format: `[IPv6]`:port or IPv4:port or hostname:port
	/// Example: `"[::1]:50053"`, `"127.0.0.1:50053"`, `"localhost:50053"`
	#[serde(default = "default_grpc_bind_address")]
	pub BindAddress:String,

	/// Maximum concurrent connections
	/// Validation: Range [10, 10000]
	/// Default: 100
	#[serde(default = "default_grpc_max_connections")]
	pub MaxConnections:u32,

	/// Request timeout in seconds
	/// Validation: Range [1, 3600] (1 second to 1 hour)
	/// Default: 30
	#[serde(default = "default_grpc_request_timeout")]
	pub RequestTimeoutSecs:u64,
}
