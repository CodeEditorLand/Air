//! # LibraryAir::Client::AirClient::Core::Client: borrow the underlying tonic client for issuing RPCs

impl ClientAirClient {
	/// Borrow the underlying tonic client for issuing RPCs. Returns
	/// `None` when the client is disconnected. Per-domain method impls
	/// call this and then `.lock().await` to obtain the mutex guard
	/// before issuing the RPC.
	pub(crate) fn Client(
		&self,
	) -> Option<&Arc<Mutex<AirServiceClient<Channel>>>> {
		self.client.as_ref()
	}
}

use std::sync::Arc;

use tokio::sync::Mutex;
use tonic::transport::Channel;

use crate::{
	Client::AirClient::ClientAirClient,
	Vine::Generated::air::air_service_client::AirServiceClient,
};
