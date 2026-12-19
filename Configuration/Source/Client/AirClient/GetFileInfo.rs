//! # Air::Client::AirClient::GetFileInfo: extended file metadata
//!
//! ## What this is
//!
//! Fetches extended metadata for one path from the daemon: size, MIME type,
//! SHA-256 checksum, modification time and an `exists` flag (false when
//! missing on the daemon side).
//!
//! ## What it refuses
//!
//! - An uninitialised client: returns `AirError::Network`; RPC failures return
//!   `AirError`.

use tonic::Request;

use crate::{
	AirError,
	Client::AirClient::{AirClient, ExtendedFileInfo},
	Vine::Generated::air::FileInfoRequest,
	dev_log,
};

impl AirClient {
	/// Gets extended file information.
	pub async fn GetFileInfo(
		&self,

		request_id:String,

		path:String,
	) -> Result<ExtendedFileInfo::Struct, AirError> {
		let PathDisplay = path.clone();

		dev_log!("grpc", "[AirClient] Getting file info for: {}", path);

		let Client = self.Client().ok_or_else(|| {
			AirError::Network("Air client not initialized".to_string())
		})?;

		let mut ClientGuard = Client.lock().await;

		match ClientGuard
			.get_file_info(Request::new(FileInfoRequest { path, request_id }))
			.await
		{
			Ok(Response) => {
				let Response = Response.into_inner();

				dev_log!(
					"grpc",
					"[AirClient] File info retrieved for: {} (exists: {})",
					PathDisplay,
					Response.exists
				);

				Ok(ExtendedFileInfo::Struct {
					checksum:Response.checksum,
					exists:Response.exists,
					mime_type:Response.mime_type,
					modified_time:Response.modified_time,
					size:Response.size,
				})
			},

			Err(Status) => {
				dev_log!(
					"grpc",
					"error: [AirClient] Get file info RPC error: {}",
					Status
				);

				Err(AirError::Network(format!(
					"Get file info RPC error: {}",
					Status
				)))
			},
		}
	}
}
