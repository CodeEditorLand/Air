impl Struct {
	/// Shared reference to the underlying client.
	pub fn Client(&self) -> &Arc<AirClient> { &self.client }
}

use std::sync::Arc;
use crate::AirError;
use crate::Client::AirClient::Struct as AirClient;
use crate::Client::AirClient::DefaultAirServerAddress::Const as DefaultAirServerAddress;
use crate::dev_log;
use crate::Client::AirServiceProvider::Struct;
