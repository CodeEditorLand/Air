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
