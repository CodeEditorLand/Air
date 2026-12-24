//! # LibraryAir::Client::AirClient::Rpc::Status::SetResourceLimits: advisory daemon ceilings
//!
//! ## Contract
//!
//! - `SetResourceLimits(<RequestID>, <MemoryLimitMb>, <CPULimitPercent>,
//!   <DiskLimitMb>) -> Result<(), AirError>`: asks the daemon to enforce
//!   ceilings on its own memory, CPU and disk use.
//! - Refuses an uninitialised client and RPC failures with `AirError::Network`,
//!   and a response with `success == false` with `AirError::ResourceLimit`
//!   (mechanism: `Result`, `match`).
//!
//! ## Limits
//!
//! - Daemon-side enforcement is advisory; OS-level cgroups still bound the
//!   process.

use tonic::Request;

use crate::AirError;
use crate::Client::AirClient::Struct as AirClient;
use crate::Vine::Generated::air::ResourceLimitsRequest;
use crate::dev_log;

impl AirClient {
	/// Sets daemon resource ceilings.
	///
	/// # Errors
	///
	/// Returns `AirError::Network` when the client is uninitialised or the RPC
	/// fails, and `AirError::ResourceLimit` when the daemon reports failure.
	pub async fn SetResourceLimits(
		&self,

		request_id:String,

		memory_limit_mb:u32,

		cpu_limit_percent:u32,

		disk_limit_mb:u32,
	) -> Result<(), AirError> {
		dev_log!(
			"grpc",
			"[AirClient] Setting resource limits: memory={}MB, cpu={}%, \
			 disk={}MB",
			memory_limit_mb,
			cpu_limit_percent,
			disk_limit_mb
		);

		let Client = self.Client().ok_or_else(|| {
			AirError::Network("Air client not initialized".to_string())
		})?;

		let mut ClientGuard = Client.lock().await;

		match ClientGuard
			.set_resource_limits(Request::new(ResourceLimitsRequest {
				cpu_limit_percent,

				disk_limit_mb,

				memory_limit_mb,

				request_id,
			}))
			.await
		{
			Ok(Response) => {
				let Response = Response.into_inner();

				if Response.success {
					dev_log!(
						"grpc",
						"[AirClient] Resource limits set successfully"
					);

					Ok(())
				} else {
					dev_log!(
						"grpc",
						"error: [AirClient] Failed to set resource limits: {}",
						Response.error
					);

					Err(AirError::ResourceLimit(Response.error))
				}
			},

			Err(Status) => {
				dev_log!(
					"grpc",
					"error: [AirClient] Set resource limits RPC error: {}",
					Status
				);

				Err(AirError::Network(format!(
					"Set resource limits RPC error: {}",
					Status
				)))
			},
		}
	}
}
