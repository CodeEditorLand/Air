impl Struct {

	/// Read the service's failure count and last response time; start
	/// `PerformRecoveryAction` when the count reaches
	/// `ConsecutiveFailuresThreshold`, and `HandleResponseTimeRecovery` when
	/// the response time exceeds `ResponseTimeThresholdMs`.
	pub(in crate::HealthCheck::Manager::HealthCheckManager) async fn TriggerRecoveryIfNeeded(
		&self,

		ServiceName:&str,
	) {
		let Some((FailureCount, ResponseTimeMs)) =
			self.ServiceHealth.read(ServiceName, |_, ServiceHealth| {
				(ServiceHealth.FailureCount, ServiceHealth.ResponseTimeMs)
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
