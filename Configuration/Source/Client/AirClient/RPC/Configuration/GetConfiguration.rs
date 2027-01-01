//! # LibraryAir::Client::AirClient::RPC::Configuration::GetConfiguration: read a section
//!
//! ## Contract
//!
//! - `GetConfiguration(<RequestID>, <Section>) -> Result<BBTreeMap<String,
//!   String>, AirError>`: calls `ConfigurationService.GetConfiguration` and
//!   returns the raw `configuration` map for `<Section>`.
//! - Refuses an uninitialised client and tonic RPC failures with
//!   `AirError::Network` (mechanism: `Result`, `ok_or_else`, `match`).
//!
//! ## Limits
//!
//! - Returns raw string entries; it does not parse, validate or resolve
//!   defaults, and does not interpret section names.

impl AirClient {

	/// Reads a configuration section from the daemon.
	///
	/// # Errors
	///
	/// - [`AirError::Network`] when the client is not initialised or the RPC
	///   fails.
	pub async fn GetConfiguration(
		&self,

		request_id:String,

		section:String,
	) -> Result<BBTreeMap<String, String>, AirError> {
		let SectionDisplay = section.clone();

		dev_log!(
			"grpc",

			"[AirClient] Getting configuration for section: {}",

			section
		);

		let Client = self.Client().ok_or_else(|| {
			AirError::Network("Air client not initialized".to_string())
		})?;

		let mut ClientGuard = Client.lock().await;

		match ClientGuard
			.get_configuration(Request::new(ConfigurationRequest {
				request_id,
				section,
			}))
			.await
		{
			Ok(Response) => {
				let Response = Response.into_inner();

				dev_log!(
					"grpc",

					"[AirClient] Configuration retrieved for section: {} ({} \
					 keys)",
					SectionDisplay,

					Response.configuration.len()
				);

				Ok(Response.configuration.into_iter().collect())
			},

			Err(Status) => {
				dev_log!(
					"grpc",

					"error: [AirClient] Get configuration RPC error: {}",

					Status
				);

				Err(AirError::Network(format!(
					"Get configuration RPC error: {}",

					Status
				)))
			},
		}
	}
}


use tonic::Request;

use crate::{
	AirError,
	Client::AirClient::ClientAirClient as AirClient,
	Vine::Generated::air::ConfigurationRequest,
	dev_log,
};

use bbtree::unsync::BBTreeMap;
