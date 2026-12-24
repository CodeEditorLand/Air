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
	/// Build a connection health report from the current connection table.
	///
	/// Connections with a heartbeat older than 120 s count as stale; active
	/// non-stale connections count as healthy; every entry counts in the
	/// total and in `ConnectionByType`.
	pub async fn GetConnectionHealthReport(&self) -> ConnectionHealthReport {
		let CurrentTime = Utility::CurrentTimestamp();

		let mut Healthy = 0;

		let mut Stale = 0;

		let mut ByType:HashMap<String, usize> = HashMap::new();

		let mut Total = 0usize;

		let _ = self.Connection.scan::<String, ()>(.., |_, ConnectionItem| {
			Total += 1;

			// 2 minutes
			let IsStale = CurrentTime - ConnectionItem.LastHeartbeat > 120000;

			if IsStale {
				Stale += 1;
			} else if ConnectionItem.IsActive {
				Healthy += 1;
			}

			*ByType
				.entry(format!("{:?}", ConnectionItem.ConnectionType))
				.or_insert(0) += 1;

			std::ops::ControlFlow::Continue(())
		});

		ConnectionHealthReport {
			ConnectionByType:ByType,

			HealthyConnection:Healthy,

			LastChecked:CurrentTime,

			StaleConnection:Stale,

			TotalConnection:Total,
		}
	}
}
