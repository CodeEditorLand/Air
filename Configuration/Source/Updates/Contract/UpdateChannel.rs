//! # LibraryAir::Updates::Contract::UpdateChannel: release channel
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

pub mod AsStr;

/// Update channel configuration.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq)]
pub enum ContractUpdateChannel {

	/// Stable release channel.
	Stable,

	/// Insiders channel.
	Insiders,

	/// Preview channel.
	Preview,
}

use serde::{Deserialize, Serialize};
