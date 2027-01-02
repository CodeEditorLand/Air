//! # HealthCheck::Manager::HealthCheckManager::Check::Update::TriggerRecoveryIfNeeded: read the service's failure count and last response time; start `PerformRecoveryAction` at `ConsecutiveFailuresThreshold` and `HandleResponseTimeRecovery` above `ResponseTimeThresholdMs`

impl ManagerHealthCheckManager {
	/// Read the service's failure count and last response time; start
	/// `PerformRecoveryAction` when the count reaches
	/// `ConsecutiveFailuresThreshold`, and `HandleResponseTimeRecovery` when
	/// the response time exceeds `ResponseTimeThresholdMs`.
	pub(in crate::HealthCheck::Manager::HealthCheckManager) async fn TriggerRecoveryIfNeeded(
		&self,

		ServiceName: &str,
	) {
		let Some((FailureCount, ResponseTimeMs)) =
			self.ServiceHealth.read(ServiceName, |_, ServiceHealth| {
				(
					ServiceHealth.Body.FailureCount,
					ServiceHealth.Body.ResponseTimeMs,
				)
			})
		else {
			return;
		};

		// Check if recovery is needed based on failure count
		if FailureCount >= self.config.ConsecutiveFailuresThreshold {
			dev_log!(
				"lifecycle",
				"warn: [HealthCheck] Service {} has {} consecutive failures, \
				 triggering recovery",
				ServiceName,
				FailureCount
			);

			self.PerformRecoveryAction(ServiceName).await;
		}

		// Check if recovery is needed based on response time
		match ResponseTimeMs {
			Some(ResponseTime) => {
				if ResponseTime > self.config.ResponseTimeThresholdMs {
					dev_log!(
						"lifecycle",
						"warn: [HealthCheck] Service {} response time {}ms \
						 exceeds threshold {}ms",
						ServiceName,
						ResponseTime,
						self.config.ResponseTimeThresholdMs
					);

					self.HandleResponseTimeRecovery(ServiceName, ResponseTime)
						.await;
				}
			},

			None => {},
		}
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
			HealthStatistics::HealthStatisticsRow as HealthStatistics,
			RecoveryAction::RecoveryActionRow as RecoveryAction,
			ServiceHealth::ServiceHealthRow as ServiceHealth,
		},
	},
	Result,
	Utility,
	dev_log,
};
