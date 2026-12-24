impl Struct {
	/// Abort and drain all registered background tasks.
	pub async fn StopAllBackgroundTasks(&self) -> Result<()> {
		let mut BackgroundTask = self.BackgroundTask.lock().await;

		let TaskCount = BackgroundTask.len();

		dev_log!("lifecycle", "Stopping {} background tasks", TaskCount);

		// Abort all tasks
		for TaskItem in BackgroundTask.drain(..) {
			TaskItem.abort();
		}

		dev_log!("lifecycle", "Stopped all {} background tasks", TaskCount);

		Ok(())
	}
}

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
