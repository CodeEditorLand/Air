impl Struct {
	/// Log a response-time warning, with different text for `grpc`,
	/// `connections` and other services, then fire every registered
	/// `RecoveryAction` whose trigger is `ResponseTimeExceeds(limit)` with
	/// `ResponseTime > limit` and `RetryCount < MaxRetries`.
	pub(in crate::HealthCheck::Manager::HealthCheckManager) async fn HandleResponseTimeRecovery(
		&self,

		ServiceName:&str,

		ResponseTime:u64,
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

		let mut Triggered:Vec<String> = Vec::new();

		let _ = self.RecoveryActions.scan::<String, ()>(.., |Name, Action| {
			if Action.ServiceName == ServiceName
				&& Action.RetryCount < Action.MaxRetries
				&& matches!(
					Action.Trigger,

					crate::HealthCheck::Contract::RecoveryTrigger::Enum::ResponseTimeExceeds(
						Limit
					) if ResponseTime > Limit
				) {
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
				"[HealthCheck] Firing response-time recovery action '{}' for {}",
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
