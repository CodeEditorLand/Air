//! # LibraryAir::Configuration::AirConfiguration::Default::DefaultgRPCBindAddress: returns the default gRPC bind address (`"[::1]:50053"`), built from `Common::Generated::Endpoint::AirgRPC_DefaultAddress`

/// Returns the default gRPC bind address (`"[::1]:50053"`), built from
/// `Common::Generated::Endpoint::AirgRPC_DefaultAddress`.
pub(crate) fn Fn() -> String {
	Common::Generated::Endpoint::AirgRPC_DefaultAddress.to_string()
}

use serde::{Deserialize, Serialize};
