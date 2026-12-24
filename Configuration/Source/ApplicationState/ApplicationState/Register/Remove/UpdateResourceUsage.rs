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
	/// Update memory and CPU usage from a fresh system sample.
	///
	/// CPU sampling sleeps one second; disk and network figures are left
	/// unchanged, and a failed sample logs a warning and stores `0.0`.
	pub async fn UpdateResourceUsage(&self) -> Result<()> {
		let Sys = System::new();

		// Memory usage - collect outside lock
		let MemoryUsage = match Sys.memory() {
			Ok(Memory) => {
				(Memory.total.as_u64() - Memory.free.as_u64()) as f64
					/ 1024.0
					/ 1024.0
			},

			Err(_) => {
				dev_log!("lifecycle", "warn: Failed to get memory usage");

				0.0
			},
		};

		// CPU usage - requires sampling, do this outside lock
		let CPUUsage = match Sys.cpu_load_aggregate() {
			Ok(CPU) => {
				tokio::time::sleep(std::time::Duration::from_secs(1)).await;

				match CPU.done() {
					Ok(CPU) => {
						(CPU.user + CPU.nice + CPU.system) as f64 * 100.0
					},

					Err(_) => {
						dev_log!(
							"lifecycle",
							"warn: Failed to get CPU usage after sampling"
						);

						0.0
					},
				}
			},

			Err(_) => {
				dev_log!(
					"lifecycle",
					"warn: Failed to start CPU load sampling"
				);

				0.0
			},
		};

		// Update state with collected metrics
		let mut Resources = self.Resources.write().await;

		Resources.MemoryUsageMb = MemoryUsage;

		Resources.CPUUsagePercent = CPUUsage;

		Resources.LastUpdated = Utility::CurrentTimestamp();

		Ok(())
	}
}
