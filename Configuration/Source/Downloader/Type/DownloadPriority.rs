use std::{path::PathBuf, sync::Arc, time::Duration};
use serde::{Deserialize, Serialize};

pub enum Enum {
	/// Runs first.
	High = 3,

	/// Default priority.
	Normal = 2,

	/// Runs after `Normal` work.
	Low = 1,

	/// Runs only when nothing else is queued.
	Background = 0,
}
