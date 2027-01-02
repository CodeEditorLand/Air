//! # LibraryAir::Configuration::AirConfiguration::Default::DefaultgRPCMaxConnections: returns the default gRPC connection limit (`100`)

/// Returns the default gRPC connection limit (`100`).
pub(crate) fn Fn() -> u32 { 100 }

use serde::{Deserialize, Serialize};
