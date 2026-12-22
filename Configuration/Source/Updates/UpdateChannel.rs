//! # LibraryAir::Updates::UpdateChannel: release channel
//!
//! ## Contract
//!
//! - `UpdateChannel`: serializable channel with variants `Stable`, `Insiders`
//!   and `Preview`.
//! - `AsStr(&self) -> &'static str`: returns the lowercase wire spelling
//!   `stable`, `insiders` or `preview`.
//!
//! ## Limits
//!
//! - Nothing at this level: plain enum; `UpdateManager` owns channel selection
//!   and persistence.

use serde::{Deserialize, Serialize};

/// Update channel configuration.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq)]
pub enum UpdateChannel {

	/// Stable release channel.
	Stable,

	/// Insiders channel.
	Insiders,

	/// Preview channel.
	Preview,
}

impl UpdateChannel {

	/// Lowercase channel name used in configuration and telemetry.
	pub fn AsStr(&self) -> &'static str {
		match self {
			UpdateChannel::Stable => "stable",

			UpdateChannel::Insiders => "insiders",

			UpdateChannel::Preview => "preview",
		}
	}
}
