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
	/// Probe the gRPC service by connecting to its configured bind address.
	pub(in crate::HealthCheck::Manager::HealthCheckManager) async fn CheckgRPCService(&self) -> (HealthStatus, Option<String>) {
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
