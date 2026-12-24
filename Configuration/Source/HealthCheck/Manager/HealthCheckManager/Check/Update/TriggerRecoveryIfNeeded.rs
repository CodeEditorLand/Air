use std::sync::{Arc, OnceLock};
use bbtree::BBTreeMap;
use tokio::sync::RwLock;
use crate::AirError;
use crate::ApplicationState::ApplicationState::Struct as ApplicationState;
use crate::ApplicationState::ServiceStatus::Enum as ServiceStatus;
use crate::Result;
use crate::Utility;
use crate::dev_log;
use crate::HealthCheck::Record::HealthCheckConfig::Struct as HealthCheckConfig;
use crate::HealthCheck::Contract::HealthCheckLevel::Enum as HealthCheckLevel;
use crate::HealthCheck::Record::HealthCheckRecord::Struct as HealthCheckRecord;
use crate::HealthCheck::Record::HealthStatistics::Struct as HealthStatistics;
use crate::HealthCheck::Contract::HealthStatus::Enum as HealthStatus;
use crate::HealthCheck::Record::RecoveryAction::Struct as RecoveryAction;
use crate::HealthCheck::Record::ServiceHealth::Struct as ServiceHealth;
use crate::HealthCheck::Manager::HealthCheckManager::Struct;

impl Struct {
	/// Read the service's failure count and last response time; start
	/// `PerformRecoveryAction` when the count reaches
	/// `ConsecutiveFailuresThreshold`, and `HandleResponseTimeRecovery` when
	/// the response time exceeds `ResponseTimeThresholdMs`.
	pub(in crate::HealthCheck::Manager::HealthCheckManager) async fn TriggerRecoveryIfNeeded(&self, ServiceName:&str) {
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
