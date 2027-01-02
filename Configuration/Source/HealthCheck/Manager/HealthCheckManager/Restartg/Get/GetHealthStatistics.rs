//! # HealthCheck::Manager::HealthCheckManager::Restartg::Get::GetHealthStatistics: count services by status and compute `AverageResponseTimeMs` and `SuccessRate` from the history

impl ManagerHealthCheckManager {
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

				match ServiceHealth.Body.Status {
					HealthStatus::Healthy => HealthyServices += 1,

					HealthStatus::Degraded => DegradedServices += 1,

					HealthStatus::Unhealthy => UnhealthyServices += 1,

					HealthStatus::Unknown => {},
				}

				std::ops::ControlFlow::Continue(())
			});

		// Get health statistics
		let mut Body = HealthStatisticsBody {
			AverageResponseTimeMs: 0.0,

			DegradedServices,

			HealthyServices,

			SuccessRate: 0.0,

			TotalChecks: history.len(),

			TotalServices,

			UnhealthyServices,
		};

		// Calculate response time and success rate
		if !history.is_empty() {
			let mut TotalResponseTime = 0;

			let mut SuccessfulChecks = 0;

			for Record in history.iter() {
				match Record.Body.ResponseTimeMs {
					Some(ResponseTime) => {
						TotalResponseTime += ResponseTime;
					},

					None => {},
				}

				if Record.Body.Status == HealthStatus::Healthy {
					SuccessfulChecks += 1;
				}
			}

			Body.AverageResponseTimeMs =
				TotalResponseTime as f64 / history.len() as f64;

			Body.SuccessRate =
				SuccessfulChecks as f64 / history.len() as f64 * 100.0;
		}

		let Row = Body.Into_Row();

		debug_assert!(
			Row.Validate().is_ok(),
			"health statistics row must validate"
		);

		Row
	}
}

use std::sync::{Arc, OnceLock};

use tokio::sync::RwLock;

use crate::{
	AirError,
	ApplicationState::{
		ApplicationState::ApplicationStateApplicationState as ApplicationState,
		ServiceStatus::ApplicationStateServiceStatus as ServiceStatus,
	},
	HealthCheck::{
		Contract::{
			HealthCheckLevel::ContractHealthCheckLevel as HealthCheckLevel,
			HealthStatus::ContractHealthStatus as HealthStatus,
		},
		Manager::HealthCheckManager::ManagerHealthCheckManager,
		Record::{
			HealthCheckConfig::HealthCheckConfiguration as HealthCheckConfig,
			HealthCheckRecord::HealthCheckRecordRow as HealthCheckRecord,
			HealthStatistics::{
				HealthStatisticsRow as HealthStatistics,
				RecordHealthStatistics as HealthStatisticsBody,
			},
			RecoveryAction::RecoveryActionRow as RecoveryAction,
			ServiceHealth::ServiceHealthRow as ServiceHealth,
		},
	},
	Result,
	Utility,
	dev_log,
};
