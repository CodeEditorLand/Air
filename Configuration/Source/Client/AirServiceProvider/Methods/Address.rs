impl Struct {

	/// Address string the underlying client was created with.
	pub fn Address(&self) -> &str { self.client.address() }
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
