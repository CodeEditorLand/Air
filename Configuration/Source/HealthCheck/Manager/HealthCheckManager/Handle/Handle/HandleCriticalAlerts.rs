impl ManagerHealthCheckManager {
	/// Log a critical warning when `status` is `Unhealthy`.
	pub(in crate::HealthCheck::Manager::HealthCheckManager) async fn HandleCriticalAlerts(
		&self,

		ServiceName:&str,

		status:&HealthStatus,
	) {
		if *status != HealthStatus::Unhealthy {
			return;
		}

		dev_log!(
			"lifecycle",
			"warn: [HealthCheck] CRITICAL: Service {} is UNHEALTHY - \
			 immediate attention required",
			ServiceName
		);

		// Fire every registered recovery action for this service that still
		// has retries left.
		let mut Triggered:Vec<String> = Vec::new();

		let _ = self.RecoveryActions.scan::<String, ()>(.., |Name, Action| {
			if Action.ServiceName == ServiceName
				&& Action.RetryCount < Action.MaxRetries
			{
				Triggered.push(Name.clone());
			}

			std::ops::ControlFlow::Continue(())
		});

		for Name in Triggered {
			let _ = self.RecoveryActions.update(&Name, |_, Action| {
				Action.RetryCount = Action.RetryCount.saturating_add(1);
			});

			dev_log!(
				"lifecycle",
				"[HealthCheck] Firing recovery action '{}' for {}",
				Name,
				ServiceName
			);

			self.PerformRecoveryAction(ServiceName).await;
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
			HealthCheckRecord::RecordHealthCheckRecord as HealthCheckRecord,
			HealthStatistics::RecordHealthStatistics as HealthStatistics,
			RecoveryAction::RecordRecoveryAction as RecoveryAction,
			ServiceHealth::RecordServiceHealthRow as ServiceHealth,
		},
	},
	Result,
	Utility,
	dev_log,
};
