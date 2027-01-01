//! # LibraryAir::Client::AirClient::RPC::Indexing::IndexFiles: index a directory tree
//!
//! ## Contract
//!
//! - `IndexFiles(<RequestID>, <Path>, <Patterns>, <ExcludePatterns>,
//!   <MaxDepth>) -> Result<IndexInfo::DTOIndexInfo, AirError>`: forwards an index
//!   request to the daemon's `AirService`.
//! - Refuses an uninitialised client and RPC failures with `AirError::Network`
//!   (mechanism: `Result`, `match`).
//!
//! ## Limits
//!
//! - `patterns`, `exclude_patterns` and `max_depth` are forwarded unchanged;
//!   the daemon owns their interpretation: `Vine`'s `index_files` passes all
//!   four to `IndexDirectory`, where `exclude_patterns` matches a file name or
//!   directory component (`*.ext` suffix or exact name) and `max_depth` bounds
//!   recursion below `path` (`0` keeps the default bound of 10).

impl AirClient {

	/// Indexes files in a directory.
	///
	/// `exclude_patterns` and `max_depth` are forwarded to the daemon, which
	/// owns their interpretation: excluded names/subtrees are skipped and
	/// `max_depth` bounds recursion (`0` keeps the default bound of 10).
	///
	/// # Errors
	///
	/// Returns `AirError::Network` when the client is uninitialised, the RPC
	/// fails, or the daemon reports `success == false` or a non-empty `error`.
	pub async fn IndexFiles(
		&self,

		request_id:String,

		path:String,

		patterns:Vec<String>,

		exclude_patterns:Vec<String>,

		max_depth:u32,
	) -> Result<IndexInfo::DTOIndexInfo, AirError> {
		dev_log!("grpc", "[AirClient] Indexing files in: {}", path);

		let Client = self.Client().ok_or_else(|| {
			AirError::Network("Air client not initialized".to_string())
		})?;

		let mut ClientGuard = Client.lock().await;

		match ClientGuard
			.index_files(Request::new(IndexRequest {
				exclude_patterns,

				max_depth,

				path,

				patterns,

				request_id,
			}))
			.await
		{
			Ok(Response) => {
				let Response = Response.into_inner();

				if !Response.success || !Response.error.is_empty() {
					let Message = if Response.error.is_empty() {
						"index files failed without an error message"
							.to_string()
					} else {
						Response.error
					};

					dev_log!(
						"grpc",

						"error: [AirClient] Index files daemon error: {}",

						Message
					);

					return Err(AirError::Network(format!(
						"Index files daemon error: {}",

						Message
					)));
				}

				dev_log!(
					"grpc",

					"[AirClient] Files indexed: {} (total size: {} bytes)",

					Response.files_indexed,

					Response.total_size
				);

				Ok(IndexInfo::DTOIndexInfo {
					files_indexed:Response.files_indexed,
					total_size:Response.total_size,
				})
			},

			Err(Status) => {
				dev_log!(
					"grpc",

					"error: [AirClient] Index files RPC error: {}",

					Status
				);

				Err(AirError::Network(format!(
					"Index files RPC error: {}",

					Status
				)))
			},
		}
	}
}

use tonic::Request;

use crate::{
	AirError,
	Client::AirClient::{DTO::IndexInfo, ClientAirClient as AirClient},
	Vine::Generated::air::IndexRequest,
	dev_log,
};
