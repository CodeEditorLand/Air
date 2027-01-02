//! # LibraryAir::Client::AirClient::Core::Address: address of the Air daemon

impl ClientAirClient {
	/// Address of the Air daemon.
	pub fn address(&self) -> &str { &self.address }
}

use crate::Client::AirClient::ClientAirClient;
