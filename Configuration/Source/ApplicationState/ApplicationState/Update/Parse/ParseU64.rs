impl Struct {

	/// Parse an unsigned 64-bit integer.
	pub fn ParseU64(Key:&str, Value:&str) -> Result<u64> {
		Value.parse::<u64>().map_err(|e| {
			AirError::Configuration(format!(
				"Invalid integer value '{}' for '{}': {}",

				Value, Key, e
			))
		})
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
