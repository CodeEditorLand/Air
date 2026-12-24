use std::{collections::HashMap, sync::Arc};
use bbtree::BBTreeMap;
use tokio::sync::{Mutex, Notify, RwLock};
use systemstat::{Platform, System};
use crate::AirError;
use crate::ApplicationState::ConnectionHealthReport::Struct as ConnectionHealthReport;
use crate::ApplicationState::ConnectionInfo::Struct as ConnectionInfo;
use crate::ApplicationState::ConnectionType::Enum as ConnectionType;
use crate::ApplicationState::PerformanceMetrics::Struct as PerformanceMetrics;
use crate::ApplicationState::RequestState::Enum as RequestState;
use crate::ApplicationState::RequestStatus::Struct as RequestStatus;
use crate::ApplicationState::ResourceUsage::Struct as ResourceUsage;
use crate::ApplicationState::ServiceStatus::Enum as ServiceStatus;
use crate::Configuration::AirConfiguration::Struct as AirConfig;
use crate::Configuration::ConfigurationManager;
use crate::Result;
use crate::Utility;
use crate::dev_log;
use crate::ApplicationState::ApplicationState::Struct;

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
