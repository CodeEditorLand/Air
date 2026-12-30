impl Struct {

	/// Whether the underlying client is connected.
	pub fn IsConnected(&self) -> bool { self.client.IsConnected() }
}

use std::sync::Arc;

use crate::{
	AirError,
	Client::{
		AirClient::{
			DefaultAirServerAddress::Const as DefaultAirServerAddress,
			Struct as AirClient,
		},
		AirServiceProvider::Struct,
	},
	dev_log,
};
