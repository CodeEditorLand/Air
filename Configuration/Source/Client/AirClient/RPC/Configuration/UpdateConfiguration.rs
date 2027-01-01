//! # LibraryAir::Client::AirClient::RPC::Configuration::UpdateConfiguration: patch a section
//!
//! ## Contract
//!
//! - `UpdateConfiguration(<RequestID>, <Section>, <Updates>) -> Result<(),
//!   AirError>`: sends the key/value pairs in `<Updates>` to the daemon, which
//!   merges them over the named section.
//! - Refuses an uninitialised client and RPC failures with `AirError::Network`,
//!   and a response with `success == false` with `AirError::Configuration`
//!   (mechanism: `Result`, `match`).
//!
//! ## Limits
//!
//! - Keys not in `<Updates>` are left to the daemon's merge; this call does not
//!   validate keys or values before sending.

impl AirClient {

	/// Updates configuration for the given section.
	///
	/// # Errors
	///
	/// Returns `AirError::Network` when the client is uninitialised or the RPC
	/// fails, and `AirError::Configuration` when the daemon reports failure.
	pub async fn UpdateConfiguration(
		&self,

		request_id:String,

		section:String,

		updates:BBTreeMap<String, String>,
	) -> Result<(), AirError> {
		let SectionDisplay = section.clone();

		dev_log!(
			"grpc",

			"[AirClient] Updating configuration for section: {} ({} keys)",

			SectionDisplay,

			updates.len()
		);

		let Client = self.Client().ok_or_else(|| {
			AirError::Network("Air client not initialized".to_string())
		})?;

		let mut ClientGuard = Client.lock().await;

		match ClientGuard
			.update_configuration(Request::new(UpdateConfigurationRequest {
				request_id,
				section,
				updates:updates.into_iter().collect(),
			}))
			.await
		{
			Ok(Response) => {
				let Response = Response.into_inner();

				if Response.success {
					dev_log!(
						"grpc",

						"[AirClient] Configuration updated successfully for \
						 section: {}",
						SectionDisplay
					);

					Ok(())
				} else {
					dev_log!(
						"grpc",

						"error: [AirClient] Failed to update configuration: {}",

						Response.error
					);

					Err(AirError::Configuration(Response.error))
				}
			},

			Err(Status) => {
				dev_log!(
					"grpc",

					"error: [AirClient] Update configuration RPC error: {}",

					Status
				);

				Err(AirError::Network(format!(
					"Update configuration RPC error: {}",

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
	Vine::Generated::air::UpdateConfigurationRequest,
	dev_log,
};

use bbtree::unsync::BBTreeMap;
