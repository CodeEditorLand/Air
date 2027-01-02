//! # ApplicationState::ApplicationState::Update::Set::GetConnectionHealthReport: build a connection health report from the current connection table

impl ApplicationStateApplicationState {
	/// Build a connection health report from the current connection table.
	///
	/// Connections with a heartbeat older than 120 s count as stale; active
	/// non-stale connections count as healthy; every entry counts in the
	/// total and in `ConnectionByType`.
	pub async fn GetConnectionHealthReport(&self) -> ConnectionHealthReport {
		let CurrentTime = Utility::CurrentTimestamp();

		let mut Healthy = 0;

		let mut Stale = 0;

		let mut ByType: BBTreeMap<String, usize> = BBTreeMap::new();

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
			ConnectionByType: ByType,

			HealthyConnection: Healthy,

			LastChecked: CurrentTime,

			StaleConnection: Stale,

			TotalConnection: Total,
		}
	}
}

use std::sync::Arc;

use bbtree::unsync::BBTreeMap;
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
