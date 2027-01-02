//! # LibraryAir::Client::AirServiceProvider::Status::SetResourceLimits: constrain the daemon
//!
//! ## Contract
//!
//! - `SetResourceLimits(<MemoryLimitMb>, <CPULimitPercent>, <DiskLimitMb>) ->
//!   Result<(), AirError>`: generates a request id and sets memory (MB), CPU
//!   (0-100%) and disk (MB) caps on the daemon.
//! - Refuses by forwarding the client's `AirError`, including
//!   `AirError::ResourceLimit` when the daemon reports failure (mechanism:
//!   `Result`).
//!
//! ## Limits
//!
//! - Daemon-side enforcement is advisory; OS-level cgroups still bound the
//!   process.

impl AirServiceProvider {
	/// Sets memory / CPU / disk caps on the daemon.
	///
	/// - `memory_limit_mb` - memory budget in MB
	/// - `cpu_limit_percent` - 0-100
	/// - `disk_limit_mb` - disk budget in MB
	///
	/// # Errors
	///
	/// Returns the client's `AirError` when the RPC fails or the daemon reports
	/// failure.
	pub async fn SetResourceLimits(
		&self,

		memory_limit_mb: u32,

		cpu_limit_percent: u32,

		disk_limit_mb: u32,
	) -> Result<(), AirError> {
		let RequestID = crate::Utility::GenerateRequestID();

		dev_log!(
			"grpc",
			"[AirServiceProvider] SetResourceLimits (request_id: {})",
			RequestID
		);

		self.client
			.SetResourceLimits(
				RequestID,
				memory_limit_mb,
				cpu_limit_percent,
				disk_limit_mb,
			)
			.await
	}
}

use crate::{
	AirError,
	Client::AirServiceProvider::ClientAirServiceProvider as AirServiceProvider,
	dev_log,
};
