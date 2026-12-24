use serde::{Deserialize, Serialize};
use crate::Updates::Contract::UpdateChannel::Enum;
use crate::Updates::Contract::UpdateChannel::Enum as UpdateChannel;

impl Enum {
	/// Lowercase channel name used in configuration and telemetry.
	pub fn AsStr(&self) -> &'static str {
		match self {
			UpdateChannel::Stable => "stable",

			UpdateChannel::Insiders => "insiders",

			UpdateChannel::Preview => "preview",
		}
	}
}
