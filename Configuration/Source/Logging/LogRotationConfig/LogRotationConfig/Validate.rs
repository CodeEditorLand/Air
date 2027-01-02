//! # LibraryAir::Logging::LogRotationConfig::LogRotationConfig::Validate: refuse `MaxFileSizeBytes` of 0 or above 10 GB and `MaxFiles` of 0 or above 365

impl LogRotationConfiguration {
	/// Refuse `MaxFileSizeBytes` of 0 or above 10 GB and `MaxFiles` of 0 or
	/// above 365.
	///
	/// # Errors
	///
	/// Returns `AirError::Internal` for the first field out of range.
	pub fn Validate(&self) -> Result<()> {
		if self.MaxFileSizeBytes == 0 {
			return Err("MaxFileSizeBytes must be greater than 0".into());
		}

		if self.MaxFileSizeBytes > 10 * 1024 * 1024 * 1024 {
			// Max 10 GB
			return Err("MaxFileSizeBytes cannot exceed 10 GB".into());
		}

		if self.MaxFiles == 0 {
			return Err("MaxFiles must be greater than 0".into());
		}

		if self.MaxFiles > 365 {
			// Max 1 year retention
			return Err("MaxFiles cannot exceed 365".into());
		}

		Ok(())
	}
}

use std::{
	path::{Path, PathBuf},
	sync::{Arc, Mutex},
	time::{SystemTime, UNIX_EPOCH},
};

use serde::{Deserialize, Serialize};
use tracing_appender::rolling::Rotation;

use crate::{
	Logging::LogRotationConfig::LogRotationConfig::LogRotationConfiguration,
	Result,
	dev_log,
};
