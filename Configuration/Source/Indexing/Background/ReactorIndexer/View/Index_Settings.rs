//! # LibraryAir::Indexing::Background::ReactorIndexer::View::Index_Settings: configuration-derived settings captured by the caller

/// Configuration-derived settings captured by the caller and applied through
/// `Command::Start` / `Command::Reconfigure`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Struct {
	/// Whether background watching and periodic scanning are enabled.
	pub Enabled: bool,

	/// Configured index storage directory (expanded by the scan worker).
	pub Index_Directory: String,

	/// Periodic full-scan interval (`UpdateIntervalMinutes.max(1) * 60`
	/// seconds).
	pub Update_Interval: Duration,

	/// Configured include patterns for scans.
	pub File_Types: Vec<String>,

	/// Configured maximum parallel indexing operations.
	pub Max_Parallel: usize,

	/// Configured maximum indexed file size in megabytes.
	pub Max_File_Size_Mb: u32,

	/// Directories watched by the watcher operation.
	pub Watch_Paths: Vec<PathBuf>,
}

#[path = "Index_Settings/Default.rs"]
pub mod Default;

#[path = "Index_Settings/From_Config.rs"]
pub mod From_Config;

#[path = "Index_Settings/From_Context.rs"]
pub mod From_Context;

use std::{
	path::PathBuf,
	time::Duration,
};
