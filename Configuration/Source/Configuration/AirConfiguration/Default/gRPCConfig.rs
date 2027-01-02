//! # LibraryAir::Configuration::AirConfiguration::Default::gRPCConfig: gRPC server configuration

/// gRPC server configuration.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct gRPCConfiguration {
	/// Bind address for gRPC server
	/// Validation: Must be a valid IP:port or hostname:port combination
	/// Format: `[IPv6]`:port or IPv4:port or hostname:port
	/// Example: `"[::1]:50053"`, `"127.0.0.1:50053"`, `"localhost:50053"`
	#[serde(
		default = "crate::Configuration::AirConfiguration::Default::DefaultgRPCBindAddress::Fn"
	)]
	pub BindAddress: String,

	/// Maximum concurrent connections
	/// Validation: Range [10, 10000]
	/// Default: 100
	#[serde(
		default = "crate::Configuration::AirConfiguration::Default::DefaultgRPCMaxConnections::Fn"
	)]
	pub MaxConnections: u32,

	/// Request timeout in seconds
	/// Validation: Range [1, 3600] (1 second to 1 hour)
	/// Default: 30
	#[serde(
		default = "crate::Configuration::AirConfiguration::Default::DefaultgRPCRequestTimeout::Fn"
	)]
	pub RequestTimeoutSecs: u64,
}

use serde::{Deserialize, Serialize};
