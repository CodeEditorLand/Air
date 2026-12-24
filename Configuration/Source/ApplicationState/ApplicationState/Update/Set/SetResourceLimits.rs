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
	/// Validate and store resource limits.
	///
	/// Each `Some` value replaces the stored cap; `None` leaves the existing
	/// cap unchanged.
	///
	/// # Errors
	///
	/// Returns `AirError::ResourceLimit` for a CPU percentage outside
	/// `0.0..=100.0`, or a zero memory or disk limit.
	pub async fn SetResourceLimits(
		&self,

		MemoryLimitMb:Option<u64>,

		CPULimitPercent:Option<f64>,

		DiskLimitMb:Option<u64>,
	) -> Result<()> {
		dev_log!(
			"lifecycle",
			"[ApplicationState] Setting resource limits memory={:?}, \
			 CPU={:?}, disk={:?}",
			MemoryLimitMb,
			CPULimitPercent,
			DiskLimitMb
		);

		// Validate CPU limit
		match CPULimitPercent {
			Some(CPU) => {
				let Invalid = AirError::ResourceLimit(
					"CPU limit must be between 0 and 100".to_string(),
				);

				A!(Guard((0.0..=100.0).contains(&CPU), Invalid));
			},

			None => {},
		}

		// Validate memory limit
		match MemoryLimitMb {
			Some(Memory) => {
				if Memory == 0 {
					return Err(AirError::ResourceLimit(
						"Memory limit must be greater than 0".to_string(),
					));
				}
			},

			None => {},
		}

		// Validate disk limit
		match DiskLimitMb {
			Some(Disk) => {
				if Disk == 0 {
					return Err(AirError::ResourceLimit(
						"Disk limit must be greater than 0".to_string(),
					));
				}
			},

			None => {},
		}

		if let Some(MemoryLimitMb) = MemoryLimitMb {
			*self.MemoryLimitMb.write().await = Some(MemoryLimitMb);

			dev_log!("lifecycle", "Memory limit set: {} MB", MemoryLimitMb);
		}

		if let Some(CPULimitPercent) = CPULimitPercent {
			*self.CPULimitPercent.write().await = Some(CPULimitPercent);

			dev_log!("lifecycle", "CPU limit set: {}%", CPULimitPercent);
		}

		if let Some(DiskLimitMb) = DiskLimitMb {
			*self.DiskLimitMb.write().await = Some(DiskLimitMb);

			dev_log!("lifecycle", "Disk limit set: {} MB", DiskLimitMb);
		}

		Ok(())
	}
}
