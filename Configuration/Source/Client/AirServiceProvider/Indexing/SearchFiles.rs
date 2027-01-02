//! # LibraryAir::Client::AirServiceProvider::Indexing::SearchFiles: full-text search
//!
//! ## Contract
//!
//! - `SearchFiles(<Query>, <Path>, <MaxResults>) ->
//!   Result<Vec<FileResult::DTOFileResult>, AirError>`: generates a request id
//!   and queries the daemon's full-text index for `<Query>` under `<Path>`.
//! - Refuses by forwarding the client's `AirError` (mechanism: `Result`).
//!
//! ## Limits
//!
//! - `max_results` of `0` is not unlimited: the daemon's `QueryIndex` maps `0`
//!   to `MaxSearchResultsDefault` (100) and caps other values at 1000.
//! - Forwards the client's hit mapping; a daemon-side `error` is returned as
//!   `AirError::Network`.

impl AirServiceProvider {
	/// Searches for `query` under `path`. `max_results` of `0` selects the
	/// daemon's `MaxSearchResultsDefault` (100), and values above 1000 are
	/// capped.
	///
	/// # Errors
	///
	/// Returns the client's `AirError` when the RPC fails.
	pub async fn SearchFiles(
		&self,

		query: String,

		path: String,

		max_results: u32,
	) -> Result<Vec<FileResult::DTOFileResult>, AirError> {
		let RequestID = crate::Utility::GenerateRequestID();

		dev_log!(
			"grpc",
			"[AirServiceProvider] SearchFiles (request_id: {}, query: {})",
			RequestID,
			query
		);

		self.client.SearchFiles(RequestID, query, path, max_results).await
	}
}

use crate::{
	AirError,
	Client::{
		AirClient::DTO::FileResult,
		AirServiceProvider::ClientAirServiceProvider as AirServiceProvider,
	},
	dev_log,
};
