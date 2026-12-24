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
