impl Struct {

	/// Parse a boolean (`true`/`false`, `1`/`0`, `yes`/`no`, `on`/`off`).
	pub fn ParseBool(Key:&str, Value:&str) -> Result<bool> {
		match Value.to_ascii_lowercase().as_str() {
			"true" | "1" | "yes" | "on" => Ok(true),

			"false" | "0" | "no" | "off" => Ok(false),

			_ => {
				Err(AirError::Configuration(format!(
					"Invalid boolean value '{}' for '{}'",

					Value, Key
				)))
			},
		}
	}
}

use std::{collections::HashMap, sync::Arc};

use bbtree::BBTreeMap;

use tokio::sync::{Mutex, Notify, RwLock};

use systemstat::{Platform, System};

use crate::{
	AirError,
	ApplicationState::{
		ApplicationState::Struct,
		ConnectionHealthReport::Struct as ConnectionHealthReport,
		ConnectionInfo::Struct as ConnectionInfo,
		ConnectionType::Enum as ConnectionType,
		PerformanceMetrics::Struct as PerformanceMetrics,
		RequestState::Enum as RequestState,
		RequestStatus::Struct as RequestStatus,
		ResourceUsage::Struct as ResourceUsage,
		ServiceStatus::Enum as ServiceStatus,
	},
	Configuration::{
		AirConfiguration::Struct as AirConfig,
		ConfigurationManager,
	},
	Result,
	Utility,
	dev_log,
};
