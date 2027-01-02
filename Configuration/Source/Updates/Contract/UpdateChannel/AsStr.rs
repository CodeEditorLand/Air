//! # LibraryAir::Updates::Contract::UpdateChannel::AsStr: lowercase channel name used in configuration and telemetry

impl ContractUpdateChannel {
	/// Lowercase channel name used in configuration and telemetry.
	pub fn AsStr(&self) -> &'static str {
		match self {
			UpdateChannel::Stable => "stable",

			UpdateChannel::Insiders => "insiders",

			UpdateChannel::Preview => "preview",
		}
	}
}

use serde::{Deserialize, Serialize};

use crate::Updates::Contract::UpdateChannel::{
	ContractUpdateChannel,
	ContractUpdateChannel as UpdateChannel,
};
