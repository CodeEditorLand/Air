//! # LibraryAir::Client::AirServiceProvider::Auth::Authenticate: authenticate a user
//!
//! ## Contract
//!
//! - `Authenticate(<Username>, <Password>, <Provider>) -> Result<String,
//!   AirError>`: generates a request id and authenticates the user against the
//!   named provider (`github`, `gitlab`, `microsoft`, ...), returning the
//!   session token.
//! - Refuses by forwarding the client's `AirError` (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Adds only request-id generation and logging; credential checking belongs
//!   to the daemon.

impl AirServiceProvider {
	/// Authenticates a user against the named provider (`"github"`,
	/// `"gitlab"`, `"microsoft"`, ...) and returns the session token on
	/// success.
	///
	/// # Errors
	///
	/// Returns the client's `AirError` when the RPC fails.
	pub async fn Authenticate(
		&self,

		username: String,

		password: String,

		provider: String,
	) -> Result<String, AirError> {
		let RequestID = crate::Utility::GenerateRequestID();

		dev_log!(
			"grpc",
			"[AirServiceProvider] Authenticate (request_id: {})",
			RequestID
		);

		self.client.Authenticate(RequestID, username, password, provider).await
	}
}

use crate::{
	AirError,
	Client::AirServiceProvider::ClientAirServiceProvider as AirServiceProvider,
	dev_log,
};
