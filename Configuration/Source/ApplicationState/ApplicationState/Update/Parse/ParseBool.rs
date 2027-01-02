//! # ApplicationState::ApplicationState::Update::Parse::ParseBool: parse a boolean (`true`/`false`, `1`/`0`, `yes`/`no`, `on`/`off`)

impl ApplicationStateApplicationState {
	/// Parse a boolean (`true`/`false`, `1`/`0`, `yes`/`no`, `on`/`off`).
	pub fn ParseBool(Key: &str, Value: &str) -> Result<bool> {
		match Hosted::Text::Flag::Parse(Value) {
			Some(Flag) => Ok(Flag),

			None => {
				Err(AirError::Configuration(format!(
					"Invalid boolean value '{}' for '{}'",
					Value, Key
				)))
			},
		}
	}
}

use std::sync::Arc;

use tokio::sync::{Mutex, Notify, RwLock};
use systemstat::{Platform, System};

use crate::{
	AirError,
	ApplicationState::{
		ApplicationState::ApplicationStateApplicationState,
		ConnectionHealthReport::ApplicationStateConnectionHealthReport as ConnectionHealthReport,
		ConnectionInfo::ApplicationStateConnectionInfo as ConnectionInfo,
		ConnectionType::ApplicationStateConnectionType as ConnectionType,
		PerformanceMetrics::ApplicationStatePerformanceMetrics as PerformanceMetrics,
		RequestState::ApplicationStateRequestState as RequestState,
		RequestStatus::ApplicationStateRequestStatus as RequestStatus,
		ResourceUsage::ApplicationStateResourceUsage as ResourceUsage,
		ServiceStatus::ApplicationStateServiceStatus as ServiceStatus,
	},
	Configuration::{
		AirConfiguration::ConfigurationAirConfiguration as AirConfig,
		ConfigurationManager,
	},
	Result,
	Utility,
	dev_log,
};
