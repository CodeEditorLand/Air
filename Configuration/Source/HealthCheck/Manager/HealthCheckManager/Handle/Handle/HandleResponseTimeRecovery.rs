//! # HealthCheck::Manager::HealthCheckManager::Handle::Handle::HandleResponseTimeRecovery: log a response-time warning for `grpc`, `connections` or other services, then fire registered `RecoveryAction`s whose trigger is `ResponseTimeExceeds(limit)` and within retry limits

impl ManagerHealthCheckManager {
	/// Log a response-time warning, with different text for `grpc`,
	/// `connections` and other services, then fire every registered
	/// `RecoveryAction` whose trigger is `ResponseTimeExceeds(limit)` with
	/// `ResponseTime > limit` and `RetryCount < MaxRetries`.
	pub(in crate::HealthCheck::Manager::HealthCheckManager) async fn HandleResponseTimeRecovery(
		&self,

		ServiceName: &str,

		ResponseTime: u64,
	) {
		dev_log!(
			"lifecycle",
			"[HealthCheck] Handling response time recovery for {}: {}ms",
			ServiceName,
			ResponseTime
		);

		match ServiceName {
			"grpc" => {
				dev_log!(
					"lifecycle",
					"warn: [HealthCheck] Response time recovery: Optimizing \
					 gRPC server for {}",
					ServiceName
				);
			},

			"connections" => {
				dev_log!(
					"lifecycle",
					"warn: [HealthCheck] Response time recovery: Optimizing \
					 connections for {}",
					ServiceName
				);
			},

			_ => {
				dev_log!(
					"lifecycle",
					"warn: [HealthCheck] Response time recovery: Generic \
					 optimization for {}",
					ServiceName
				);
			},
		}

		let mut Triggered: Vec<String> = Vec::new();

		let _ = self.RecoveryActions.scan::<String, ()>(.., |Name, Action| {
			if Action.Body.ServiceName == ServiceName
				&& Action.Body.RetryCount < Action.Body.MaxRetries
				&& matches!(
					Action.Body.Trigger,

					crate::HealthCheck::Contract::RecoveryTrigger::ContractRecoveryTrigger::ResponseTimeExceeds(
						Limit
					) if ResponseTime > Limit
				) {
				Triggered.push(Name.clone());
			}

			std::ops::ControlFlow::Continue(())
		});

		for Name in Triggered {
			let _ = self.RecoveryActions.update(&Name, |_, Action| {
				Action.Body.RetryCount =
					Action.Body.RetryCount.saturating_add(1);

				let Measure = Action.Body.Measure();

				Action.Measure = Measure;
			});

			dev_log!(
				"lifecycle",
				"[HealthCheck] Firing response-time recovery action '{}' for {}",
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
