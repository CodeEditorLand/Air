//! # LibraryAir::Client::AirServiceProvider::Methods::Address: address string the underlying client was created with

impl ClientAirServiceProvider {
	/// Address string the underlying client was created with.
	pub fn Address(&self) -> &str { self.client.address() }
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
