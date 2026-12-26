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
