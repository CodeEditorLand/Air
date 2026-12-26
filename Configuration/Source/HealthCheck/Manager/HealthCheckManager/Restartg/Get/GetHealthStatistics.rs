impl Struct {

	/// Count services by status and compute `AverageResponseTimeMs` and
	/// `SuccessRate` from the history. `TotalChecks` is the history length;
	/// the average divides by that length even for records with
	/// `ResponseTimeMs` `None`, and `SuccessRate` is the percentage of
	/// `Healthy` records.
	pub async fn GetHealthStatistics(&self) -> HealthStatistics {
		let history = self.HealthHistory.read().await;

		// Count service statuses
		let mut HealthyServices = 0;

		let mut DegradedServices = 0;

		let mut UnhealthyServices = 0;

		let mut TotalServices = 0usize;

		let _ =
			self.ServiceHealth.scan::<String, ()>(.., |_, ServiceHealth| {
				TotalServices += 1;

				match ServiceHealth.Status {
					HealthStatus::Healthy => HealthyServices += 1,

					HealthStatus::Degraded => DegradedServices += 1,

					HealthStatus::Unhealthy => UnhealthyServices += 1,

					HealthStatus::Unknown => {},
				}

				std::ops::ControlFlow::Continue(())
			});

		// Get health statistics
		let mut Statistics = HealthStatistics {
			AverageResponseTimeMs:0.0,

			DegradedServices,

			HealthyServices,

			SuccessRate:0.0,

			TotalChecks:history.len(),

			TotalServices,

			UnhealthyServices,
		};

		// Calculate response time and success rate
		if !history.is_empty() {
			let mut TotalResponseTime = 0;

			let mut SuccessfulChecks = 0;

			for Record in history.iter() {
				match Record.ResponseTimeMs {
					Some(ResponseTime) => {
						TotalResponseTime += ResponseTime;
					},

					None => {},
				}

				if Record.Status == HealthStatus::Healthy {
					SuccessfulChecks += 1;
				}
			}

			Statistics.AverageResponseTimeMs =
				TotalResponseTime as f64 / history.len() as f64;

			Statistics.SuccessRate =
				SuccessfulChecks as f64 / history.len() as f64 * 100.0;
		}

		Statistics
	}
}

use std::sync::{Arc, OnceLock};

use bbtree::BBTreeMap;

use tokio::sync::RwLock;

use crate::{
	AirError,
	ApplicationState::{
		ApplicationState::Struct as ApplicationState,
		ServiceStatus::Enum as ServiceStatus,
	},
	HealthCheck::{
		Contract::{
			HealthCheckLevel::Enum as HealthCheckLevel,
			HealthStatus::Enum as HealthStatus,
		},
		Manager::HealthCheckManager::Struct,
		Record::{
			HealthCheckConfig::Struct as HealthCheckConfig,
			HealthCheckRecord::Struct as HealthCheckRecord,
			HealthStatistics::Struct as HealthStatistics,
			RecoveryAction::Struct as RecoveryAction,
			ServiceHealth::Struct as ServiceHealth,
		},
	},
	Result,
	Utility,
	dev_log,
};
