//! # LibraryAir::Client::AirServiceProvider::Methods::IsConnected: whether the underlying client is connected

impl ClientAirServiceProvider {
	/// Whether the underlying client is connected.
	pub fn IsConnected(&self) -> bool { self.client.IsConnected() }
}

use std::sync::Arc;

use crate::{
	AirError,
	Client::{
		AirClient::{
			ClientAirClient as AirClient,
			DefaultAirServerAddress::Const as DefaultAirServerAddress,
		},
		AirServiceProvider::ClientAirServiceProvider,
	},
	dev_log,
};
