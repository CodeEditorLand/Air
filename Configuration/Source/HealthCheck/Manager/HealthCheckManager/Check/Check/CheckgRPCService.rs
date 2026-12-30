impl Struct {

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
