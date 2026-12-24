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

pub mod ImplDefault;

/// Log rotation strategies
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq)]
pub enum Enum {
	/// Rotate daily
	Daily,

	/// Rotate every hour
	Hourly,

	/// Rotate every minute (for debugging)
	Minutely,

	/// Never rotate automatically
	Never,
}
