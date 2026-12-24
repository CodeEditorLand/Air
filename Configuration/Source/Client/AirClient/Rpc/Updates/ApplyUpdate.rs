//! # LibraryAir::Client::AirClient::Rpc::Updates::ApplyUpdate: apply a downloaded update
//!
//! ## Contract
//!
//! - `ApplyUpdate(<RequestID>, <Version>, <UpdatePath>) -> Result<(),
//!   AirError>`: calls `UpdateService.ApplyUpdate`; returns `Ok(())` when
//!   `success` is true and `AirError::Internal(<Error>)` when it is false.
//! - Refuses an uninitialised client with `AirError::Network` and a tonic RPC
//!   failure with `AirError::Network` (mechanism: `Result`, `ok_or_else`,
//!   `match`).
//!
//! ## Limits
//!
//! - Forwards `<Version>` and `<UpdatePath>` verbatim; it does not check that
//!   the path exists or verify the package.

impl AirClient {
	/// Applies an update package.
	///
	/// # Arguments
	///
	/// - `request_id` - opaque correlation id.
	/// - `version` - the version string of the update being applied.
	/// - `update_path` - filesystem path of the downloaded update bundle.
	///
	/// # Errors
	///
	/// - [`AirError::Network`] when the client is not initialised or the RPC
	///   fails.
	/// - [`AirError::Internal`] when the daemon reports `success == false`.
	pub async fn ApplyUpdate(
		&self,

		request_id:String,

		version:String,

		update_path:String,
	) -> Result<(), AirError> {
		dev_log!("grpc", "[AirClient] Applying update version: {}", version);

		let Client = self.Client().ok_or_else(|| {
			AirError::Network("Air client not initialized".to_string())
		})?;

		let mut ClientGuard = Client.lock().await;

		match ClientGuard
			.apply_update(Request::new(ApplyUpdateRequest {
				request_id,
				update_path,
				version,
			}))
			.await
		{
			Ok(Response) => {
				let Response = Response.into_inner();

				if Response.success {
					dev_log!("grpc", "[AirClient] Update applied successfully");

					Ok(())
				} else {
					dev_log!(
						"grpc",
						"error: [AirClient] Update application failed: {}",
						Response.error
					);

					Err(AirError::Internal(Response.error))
				}
			},

			Err(Status) => {
				dev_log!(
					"grpc",
					"error: [AirClient] Apply update RPC error: {}",
					Status
				);

				Err(AirError::Network(format!(
					"Apply update RPC error: {}",
					Status
				)))
			},
		}
	}
}

use tonic::Request;

use crate::AirError;
use crate::Client::AirClient::Struct as AirClient;
use crate::Vine::Generated::air::ApplyUpdateRequest;
use crate::dev_log;
