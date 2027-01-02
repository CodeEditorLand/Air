//! # HealthCheck::Manager::HealthCheckManager::Check::Check::CheckgRPCService: probe the gRPC service by connecting to its configured bind address

impl ManagerHealthCheckManager {
	/// Probe the gRPC service by connecting to its configured bind address.
	pub(in crate::HealthCheck::Manager::HealthCheckManager) async fn CheckgRPCService(
		&self,
	) -> (HealthStatus, Option<String>) {
		dev_log!("lifecycle", "[HealthCheck] Checking gRPC service health");

		let Some(State) = self.State.get() else {
			return (
				HealthStatus::Unhealthy,
				Some("gRPC service state unavailable".to_string()),
			);
		};

		if let Some(ServiceStatus::Error(e)) =
			State.GetServiceStatus("grpc").await
		{
			return (
				HealthStatus::Unhealthy,
				Some(format!("gRPC service error: {}", e)),
			);
		}

		let BindAddress = State.GetBindAddress().await;

		match tokio::time::timeout(
			std::time::Duration::from_secs(2),
			tokio::net::TcpStream::connect(&BindAddress),
		)
		.await
		{
			Ok(Ok(_)) => {
				dev_log!("lifecycle", "[HealthCheck] gRPC service healthy");

				(HealthStatus::Healthy, None)
			},

			Ok(Err(e)) => {
				(
					HealthStatus::Unhealthy,
					Some(format!(
						"gRPC bind address {} is unreachable: {}",
						BindAddress, e
					)),
				)
			},

			Err(_) => {
				(
					HealthStatus::Unhealthy,
					Some(format!(
						"gRPC bind address {} timed out",
						BindAddress
					)),
				)
			},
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
