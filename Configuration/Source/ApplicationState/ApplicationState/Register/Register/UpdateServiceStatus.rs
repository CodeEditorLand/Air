impl Struct {

	/// Update service status after validating the service name.
	///
	/// # Errors
	///
	/// Returns `AirError::Configuration` for an empty service name.
	pub async fn UpdateServiceStatus(
		&self,

		Service:&str,

		Status:ServiceStatus,
	) -> Result<()> {
		if Service.is_empty() {
			return Err(AirError::Configuration(
				"Service name cannot be empty".to_string(),
			));
		}

		let StatusClone = Status.clone();

		let _ = self.ServiceStatus.insert(Service.to_string(), Status);

		dev_log!(
			"lifecycle",

			"Service status updated: {} -> {:?}",

			Service,

			StatusClone
		);

		Ok(())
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
