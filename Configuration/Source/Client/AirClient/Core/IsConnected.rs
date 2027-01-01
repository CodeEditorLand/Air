impl ClientAirClient {

	/// Whether the client is connected to the Air daemon.
	pub fn IsConnected(&self) -> bool { self.client.is_some() }
}

use crate::Client::AirClient::ClientAirClient;
