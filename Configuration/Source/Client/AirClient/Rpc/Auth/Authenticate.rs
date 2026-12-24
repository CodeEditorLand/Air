//! # LibraryAir::Client::AirClient::Rpc::Auth::Authenticate: authenticate a user
//!
//! ## Contract
//!
//! - `Authenticate(<RequestID>, <Username>, <Password>, <Provider>) ->
//!   Result<String, AirError>`: calls `AuthenticationService.Authenticate`;
//!   returns `token` when `success` is true and
//!   `AirError::Authentication(<Error>)` otherwise.
//! - Refuses an uninitialised client and tonic RPC failures with
//!   `AirError::Network` (mechanism: `Result`, `ok_or_else`, `match`).
//!
//! ## Limits
//!
//! - Does not validate or store the returned token; the caller owns it.
//! - `<Provider>` is forwarded verbatim; no provider names are checked here.

impl AirClient {
	/// Authenticates a user with the Air daemon.
	///
	/// # Arguments
	///
	/// - `request_id` - opaque correlation id.
	/// - `username` / `password` - credentials.
	/// - `provider` - authentication provider name passed to the daemon.
	///
	/// # Errors
	///
	/// - [`AirError::Network`] when the client is not initialised or the RPC
	///   fails.
	/// - [`AirError::Authentication`] when the daemon reports `success ==
	///   false`.
	///
	/// # Returns
	///
	/// On `Ok`, the session token string from the daemon.
	pub async fn Authenticate(
		&self,

		request_id:String,

		username:String,

		password:String,

		provider:String,
	) -> Result<String, AirError> {
		dev_log!(
			"grpc",
			"[AirClient] Authenticating user '{}' with provider '{}'",
			username,
			provider
		);

		let UsernameDisplay = username.clone();

		let Client = self.Client().ok_or_else(|| {
			AirError::Network("Air client not initialized".to_string())
		})?;

		let mut ClientGuard = Client.lock().await;

		match ClientGuard
			.authenticate(Request::new(AuthenticationRequest {
				password,
				provider,
				request_id,
				username,
			}))
			.await
		{
			Ok(Response) => {
				let Response = Response.into_inner();

				if Response.success {
					dev_log!(
						"grpc",
						"[AirClient] Authentication successful for user '{}'",
						UsernameDisplay
					);

					Ok(Response.token)
				} else {
					dev_log!(
						"grpc",
						"error: [AirClient] Authentication failed for user \
						 '{}': {}",
						UsernameDisplay,
						Response.error
					);

					Err(AirError::Authentication(Response.error))
				}
			},

			Err(Status) => {
				dev_log!(
					"grpc",
					"error: [AirClient] Authentication RPC error: {}",
					Status
				);

				Err(AirError::Network(format!(
					"Authentication RPC error: {}",
					Status
				)))
			},
		}
	}
}

use tonic::Request;

use crate::AirError;
use crate::Client::AirClient::Struct as AirClient;
use crate::Vine::Generated::air::AuthenticationRequest;
use crate::dev_log;
