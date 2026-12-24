impl Struct {
	/// Address string the underlying client was created with.
	pub fn Address(&self) -> &str { self.client.address() }
}

use std::sync::Arc;
use crate::AirError;
use crate::Client::AirClient::Struct as AirClient;
use crate::Client::AirClient::DefaultAirServerAddress::Const as DefaultAirServerAddress;
use crate::dev_log;
use crate::Client::AirServiceProvider::Struct;
