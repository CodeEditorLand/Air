impl Struct {
	/// Whether the underlying client is connected.
	pub fn IsConnected(&self) -> bool { self.client.IsConnected() }
}

use std::sync::Arc;
use crate::AirError;
use crate::Client::AirClient::Struct as AirClient;
use crate::Client::AirClient::DefaultAirServerAddress::Const as DefaultAirServerAddress;
use crate::dev_log;
use crate::Client::AirServiceProvider::Struct;
