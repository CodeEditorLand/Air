//! # LibraryAir::Client::AirClient::Core::New: connects to the Air daemon at `address` and returns a ready-to-use client

impl ClientAirClient {
	/// Connects to the Air daemon at `address` and returns a ready-to-use
	/// client.
	///
	/// # Arguments
	///
	/// * `address` - gRPC server address (e.g. `"http://[::1]:50053"`).
	///
	/// # Errors
	///
	/// - [`AirError::Network`] if the address parses as a tonic `Endpoint` but
	///   the underlying connection attempt fails.
	/// - [`AirError::Validation`] if the address string is malformed.
	pub async fn new(address: &str) -> Result<Self, AirError> {
		dev_log!(
			"grpc",
			"[AirClient] Connecting to Air daemon at: {}",
			address
		);

		let Endpoint =
			address.parse::<tonic::transport::Endpoint>().map_err(|E| {
				dev_log!(
					"grpc",
					"error: [AirClient] Failed to parse address '{}': {}",
					address,
					E
				);

				AirError::Validation(format!(
					"Invalid address '{}': {}",
					address, E
				))
			})?;

		dev_log!(
			"grpc",
			"[AirClient] Successfully connected to Air daemon at: {}",
			address
		);

		Ok(Self {
			address: address.to_string(),
			client: Some(Arc::new(Mutex::new(AirServiceClient::new(
				Endpoint.connect().await.map_err(|E| {
					dev_log!(
						"grpc",
						"error: [AirClient] Failed to connect to Air daemon: {}",
						E
					);

					AirError::Network(format!("Connection failed: {}", E))
				})?,
			)))),
		})
	}
}

use std::sync::Arc;

use tokio::sync::Mutex;

use crate::{
	AirError,
	Client::AirClient::ClientAirClient,
	Vine::Generated::air::air_service_client::AirServiceClient,
	dev_log,
};
