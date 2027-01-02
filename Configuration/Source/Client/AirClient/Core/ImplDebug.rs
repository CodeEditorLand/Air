//! # LibraryAir::Client::AirClient::Core::ImplDebug: `Debug` for `ClientAirClient`

impl std::fmt::Debug for ClientAirClient {
	fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		write!(f, "AirClient({})", self.address)
	}
}

use crate::Client::AirClient::ClientAirClient;
