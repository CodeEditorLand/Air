//! # Air::Client::AirClient::SearchFiles: search the index
//!
//! ## Contract
//!
//! - `SearchFiles(<RequestId>, <Query>, <Path>, <MaxResults>) ->
//!   Result<Vec<FileResult::Struct>, AirError>`: issues a search request to the
//!   daemon's `AirService`.
//! - Refuses an uninitialised client and RPC failures with `AirError::Network`
//!   (mechanism: `Result`, `match`).
//!
//! ## Limits
//!
//! - Discards the response and returns an empty vector on every successful RPC
//!   even though `SearchResponse` carries `results`; no hit is mapped.
//! - `max_results` is forwarded unchanged; the daemon's `QueryIndex` maps `0`
//!   to `MaxSearchResultsDefault` (100) and caps other values at 1000, so `0`
//!   is not unlimited.
//! - `SearchResponse.error` is not checked.

use tonic::Request;

use crate::{
	AirError,
	Client::AirClient::{AirClient, FileResult},
	Vine::Generated::air::SearchRequest,
	dev_log,
};

impl AirClient {
	/// Searches the index for files matching `query`.
	///
	/// `max_results` is forwarded to the daemon, where `0` selects
	/// `MaxSearchResultsDefault` (100) and values above 1000 are capped.
	///
	/// # Errors
	///
	/// Returns `AirError::Network` when the client is uninitialised or the RPC
	/// fails.
	pub async fn SearchFiles(
		&self,

		request_id:String,

		query:String,

		path:String,

		max_results:u32,
	) -> Result<Vec<FileResult::Struct>, AirError> {
		dev_log!(
			"grpc",
			"[AirClient] Searching for files with query: '{}' in: {}",
			query,
			path
		);

		let Client = self.Client().ok_or_else(|| {
			AirError::Network("Air client not initialized".to_string())
		})?;

		let mut ClientGuard = Client.lock().await;

		match ClientGuard
			.search_files(Request::new(SearchRequest {
				max_results,
				path,
				query,
				request_id,
			}))
			.await
		{
			Ok(_Response) => {
				dev_log!("grpc", "[AirClient] Search completed");

				// The response results are not mapped; return an empty list.
				Ok(Vec::new())
			},

			Err(Status) => {
				dev_log!(
					"grpc",
					"error: [AirClient] Search files RPC error: {}",
					Status
				);

				Err(AirError::Network(format!(
					"Search files RPC error: {}",
					Status
				)))
			},
		}
	}
}
