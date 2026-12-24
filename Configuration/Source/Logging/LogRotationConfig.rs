//! # LibraryAir::Logging::LogRotationConfig: log rotation policy
//!
//! ## Contract
//!
//! - `LogRotationConfig { MaxFileSizeBytes, MaxFiles, Rotation, Compress,
//!   LogDirectory, LogFilePrefix }`: serializable rotation policy; `Default`
//!   sets 100 MB, 30 files, `Daily`, compression on, `./Log` and prefix `Air`.
//! - `LogRotation { Daily, Hourly, Minutely, Never }`: rotation strategy;
//!   `Default` is `Daily`.
//! - `LogRotationConfig::Validate(&self) -> Result<()>`: refuses
//!   `MaxFileSizeBytes` of 0 or above 10 GB and `MaxFiles` of 0 or above 365.
//! - `LogRotationConfig::ToTracingRotation(&self) -> Rotation`: maps `Daily` to
//!   `DAILY`, `Hourly` to `HOURLY`, and both `Minutely` and `Never` to `NEVER`.
//! - Refuses `<Config>` with an out-of-range `MaxFileSizeBytes` or `MaxFiles`
//!   when `Validate` returns `AirError::Internal` (mechanism: `Result`).
//!
//! ## Limits
//!
//! - `Validate` checks only `MaxFileSizeBytes` and `MaxFiles`; it does not
//!   check `LogDirectory`, `LogFilePrefix` or the rotation strategy.
//! - `ToTracingRotation` has no minutely rotation: `Minutely` becomes `NEVER`.

use std::{
	collections::HashMap,
	path::{Path, PathBuf},
	sync::{Arc, Mutex},
	time::{SystemTime, UNIX_EPOCH},
};

use serde::{Deserialize, Serialize};
use tracing_appender::rolling::Rotation;

use crate::Result;
use crate::dev_log;

pub mod LogRotationConfig;

pub mod LogRotation;
