//! # LibraryAir::Client::AirClient::Rpc::Indexing::SearchFiles: search the index
//!
//! ## Contract
//!
//! - `SearchFiles(<RequestID>, <Query>, <Path>, <MaxResults>) ->
//!   Result<Vec<FileResult::Struct>, AirError>`: issues a search request to the
//!   daemon's `AirService`.
//! - Refuses an uninitialised client and RPC failures with `AirError::Network`
//!   (mechanism: `Result`, `match`).
//!
//! ## Limits
//!
//! - `max_results` is forwarded unchanged; the daemon's `QueryIndex` maps `0`
//!   to `MaxSearchResultsDefault` (100) and caps other values at 1000, so `0`
//!   is not unlimited.
//! - `SearchResponse.total_results` is not forwarded; the returned vector
//!   length is the client's only hit count.

impl AirClient {
	/// Searches the index for files matching `query`.
	///
	/// `max_results` is forwarded to the daemon, where `0` selects
	/// `MaxSearchResultsDefault` (100) and values above 1000 are capped.
	///
	/// # Errors
	///
	/// Returns `AirError::Network` when the client is uninitialised, the RPC
	/// fails, or the daemon reports a non-empty `error`.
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
			Ok(Response) => {
				let Response = Response.into_inner();

				if !Response.error.is_empty() {
					dev_log!(
						"grpc",
						"error: [AirClient] Search files daemon error: {}",
						Response.error
					);

					return Err(AirError::Network(format!(
						"Search files daemon error: {}",
						Response.error
					)));
				}

				let Hits:Vec<FileResult::Struct> = Response
					.results
					.into_iter()
					.map(|Hit| {
						FileResult::Struct {
							line_number:Hit.line_number,

							match_preview:Hit.match_preview,

							path:Hit.path,

							size:Hit.size,
						}
					})
					.collect();

				dev_log!(
					"grpc",
					"[AirClient] Search completed: {} results",
					Hits.len()
				);

				Ok(Hits)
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

use tonic::Request;

use crate::AirError;
use crate::Client::AirClient::Struct as AirClient;
use crate::Client::AirClient::Dto::FileResult;
use crate::Vine::Generated::air::SearchRequest;
use crate::dev_log;
