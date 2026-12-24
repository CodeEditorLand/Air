impl Struct {
	/// Clean up stale connections and return how many were removed.
	///
	/// Removes connections whose last heartbeat is older than
	/// `TimeoutSeconds` seconds.
	pub async fn CleanupStaleConnections(
		&self,

		TimeoutSeconds:u64,
	) -> Result<usize> {
		let CurrentTime = Utility::CurrentTimestamp();

		let TimeoutMs = TimeoutSeconds * 1000;

		let mut RemovedCount = 0;

		let mut RemovedByType:HashMap<String, usize> = HashMap::new();

		let mut Stale:Vec<String> = Vec::new();

		let _ = self.Connection.scan::<String, ()>(.., |ID, Connection| {
			if CurrentTime - Connection.LastHeartbeat > TimeoutMs {
				dev_log!(
					"lifecycle",
					"warn: Removing stale connection: {} - {} ({:?}) - idle: \
					 {}ms",
					ID,
					Connection.ClientID,
					Connection.ConnectionType,
					CurrentTime - Connection.LastHeartbeat
				);

				*RemovedByType
					.entry(format!("{:?}", Connection.ConnectionType))
					.or_insert(0) += 1;

				RemovedCount += 1;

				Stale.push(ID.clone());
			}

			std::ops::ControlFlow::Continue(())
		});

		for ID in Stale {
			self.Connection.remove(&ID);
		}

		if RemovedCount > 0 {
			dev_log!(
				"lifecycle",
				"Cleaned up {} stale connections",
				RemovedCount
			);

			for (ConnType, Count) in RemovedByType {
				dev_log!(
					"lifecycle",
					"  - {} connections: {}",
					ConnType,
					Count
				);
			}
		}

		Ok(RemovedCount)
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
