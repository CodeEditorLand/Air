//! # Air::Updates::UpdateChannel: release channel
//!
//! ## What this is
//!
//! The serializable update channel enum (`Stable`, `Insiders`, `Preview`)
//! with lowercase `as_str` spellings.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a plain enum; the update manager owns channel
//!   selection.

use serde::{Deserialize, Serialize};

/// Update channel configuration
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq)]
pub enum UpdateChannel {
	Stable,

	Insiders,

	Preview,
}

impl UpdateChannel {
	pub fn as_str(&self) -> &'static str {
		match self {
			UpdateChannel::Stable => "stable",

			UpdateChannel::Insiders => "insiders",

			UpdateChannel::Preview => "preview",
		}
	}
}
