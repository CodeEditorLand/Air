/// Returns the default gRPC bind address (`"[::1]:50053"`), built from
/// `Common::Generated::Endpoint::AirGRPC_DefaultAddress`.
pub(crate) fn Fn() -> String {

	Common::Generated::Endpoint::AirGRPC_DefaultAddress.to_string()
}

use serde::{Deserialize, Serialize};
