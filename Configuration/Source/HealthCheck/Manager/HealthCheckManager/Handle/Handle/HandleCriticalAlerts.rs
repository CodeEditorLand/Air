impl Struct {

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
