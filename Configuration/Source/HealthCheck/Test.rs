//! # LibraryAir::HealthCheck::Test: health check manager unit tests
//!
//! ## Contract
//!
//! - Proves: a probe without attached application state reports `Unhealthy`;
//!   service-status probes map `Starting` to `Degraded`, `Running` to `Healthy`
//!   and `Error` to `Unhealthy`; the gRPC probe reports `Healthy` when the
//!   configured bind address accepts connections and `Unhealthy` once it does
//!   not; the connections probe reports `Degraded` for a stale connection.
//! - `MUST NOT` ship: the parent declares `mod Test` under `#[cfg(test)]`.
//!
//! ## Limits
//!
//! - The gRPC probe test binds a loopback port; no real Vine server is started.

#[cfg(test)]
mod Test {
	async fn TestState(config:AirConfig) -> Arc<ApplicationState> {
		Arc::new(ApplicationState::New(Arc::new(config)).await.unwrap())
	}

	/// Assertion: a registered service without attached state is `Unhealthy`.
	#[tokio::test]
	async fn test_probe_requires_attached_state() {
		let manager = HealthCheckManager::new(None);

		manager
			.RegisterService(
				"authentication".to_string(),

				HealthCheckLevel::Alive,
			)
			.await
			.unwrap();

		assert_eq!(
			manager.CheckService("authentication").await.unwrap(),

			HealthStatus::Unhealthy
		);
	}

	/// Assertion: service-status probes reflect the recorded lifecycle state.
	#[tokio::test]
	async fn test_probe_reads_service_status() {
		let state = TestState(AirConfig::default()).await;

		let manager = HealthCheckManager::new(None);

		manager.AttachApplicationState(state.clone());

		manager
			.RegisterService(
				"authentication".to_string(),

				HealthCheckLevel::Functional,
			)
			.await
			.unwrap();

		assert_eq!(
			manager.CheckService("authentication").await.unwrap(),

			HealthStatus::Degraded
		);

		state
			.UpdateServiceStatus("authentication", ServiceStatus::Running)
			.await
			.unwrap();

		assert_eq!(
			manager.CheckService("authentication").await.unwrap(),

			HealthStatus::Healthy
		);

		state
			.UpdateServiceStatus(
				"authentication",

				ServiceStatus::Error("boom".to_string()),
			)
			.await
			.unwrap();

		assert_eq!(
			manager.CheckService("authentication").await.unwrap(),

			HealthStatus::Unhealthy
		);
	}

	/// Assertion: the gRPC probe connects to the configured bind address.
	#[tokio::test]
	async fn test_probe_checks_grpc_bind_address() {
		let listener =
			tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();

		let address = listener.local_addr().unwrap().to_string();

		let mut config = AirConfig::default();

		config.gRPC.BindAddress = address;

		let state = TestState(config).await;

		let manager = HealthCheckManager::new(None);

		manager.AttachApplicationState(state);

		manager
			.RegisterService("grpc".to_string(), HealthCheckLevel::Responsive)
			.await
			.unwrap();

		assert_eq!(
			manager.CheckService("grpc").await.unwrap(),

			HealthStatus::Healthy
		);

		drop(listener);

		assert_eq!(
			manager.CheckService("grpc").await.unwrap(),

			HealthStatus::Unhealthy
		);
	}

	/// Assertion: the connections probe reports `Degraded` for a stale
	/// connection.
	#[tokio::test]
	async fn test_probe_checks_connection_health() {
		let state = TestState(AirConfig::default()).await;

		let manager = HealthCheckManager::new(None);

		manager.AttachApplicationState(state.clone());

		manager
			.RegisterService(
				"connections".to_string(),

				HealthCheckLevel::Responsive,
			)
			.await
			.unwrap();

		assert_eq!(
			manager.CheckService("connections").await.unwrap(),

			HealthStatus::Healthy
		);

		let _ = state.Connection.insert(
			"conn-1".to_string(),

			ConnectionInfo {
				ClientID:"client".to_string(),
				ClientVersion:"1.0.0".to_string(),
				ConnectionID:"conn-1".to_string(),
				ConnectionType:ConnectionType::External,
				IsActive:true,
				LastHeartbeat:0,
				ProtocolVersion:1,
			},
		);

		assert_eq!(
			manager.CheckService("connections").await.unwrap(),

			HealthStatus::Degraded
		);
	}

	/// Assertion: health rows are canonical Container measurement rows with
	/// NoticeID, .Body access, Validate and populated ContainerMeasure.
	#[tokio::test]
	async fn test_health_rows_are_container_measurements() {
		let state = TestState(AirConfig::default()).await;

		let manager = HealthCheckManager::new(None);

		manager.AttachApplicationState(state);

		manager
			.RegisterService(
				"authentication".to_string(),

				HealthCheckLevel::Alive,
			)
			.await
			.unwrap();

		let Service = manager
			.GetServiceHealth("authentication")
			.await
			.expect("service health row");

		assert!(Service.Validate().is_ok());

		assert_eq!(
			Service.NoticeID,

			"AirHealthCheckServiceHealth:authentication"
		);

		assert_eq!(Service.Body.ServiceName, "authentication");

		assert!(Service.Measure.Validate().is_ok());

		assert_eq!(Service.Measure.Count.Value(), 1);

		let _ = manager.CheckService("authentication").await.unwrap();

		let History:Vec<HealthCheckRecordRow> = manager
			.GetHealthHistory(Some("authentication"), Some(1))
			.await;

		assert_eq!(History.len(), 1);

		assert!(History[0].Validate().is_ok());

		assert!(History[0].NoticeID.starts_with("AirHealthCheckRecord:"));

		assert!(History[0].Measure.Validate().is_ok());

		assert_eq!(History[0].Body.ServiceName, "authentication");

		let Statistics:HealthStatisticsRow = manager.GetHealthStatistics().await;

		assert!(Statistics.Validate().is_ok());

		assert_eq!(Statistics.NoticeID, "AirHealthCheckStatistics");

		assert!(Statistics.Measure.Validate().is_ok());

		assert_eq!(Statistics.Body.TotalServices, 1);

		assert!(Statistics.Body.OverallHealthPercentage() >= 0.0);

		let Action = RecoveryActionBody {
			Name:"restart-authentication".to_string(),

			ServiceName:"authentication".to_string(),

			Trigger:RecoveryTrigger::ServiceUnresponsive,

			Action:RecoveryActionType::RestartService,

			MaxRetries:2,

			RetryCount:0,
		};

		let Action_Row = Action.Into_Row();

		assert!(Action_Row.Validate().is_ok());

		assert_eq!(
			Action_Row.NoticeID,

			"AirHealthCheckRecoveryAction:restart-authentication"
		);

		assert!(Action_Row.Measure.Validate().is_ok());

		manager.RegisterRecoveryAction(Action_Row).await.unwrap();

		let Indicators = PerformanceIndicatorsBody::default().Into_Row();

		assert!(Indicators.Validate().is_ok());

		assert_eq!(
			Indicators.NoticeID,

			"AirHealthCheckPerformanceIndicators"
		);

		assert!(Indicators.Measure.Validate().is_ok());
	}

	use std::sync::Arc;

	use crate::{
		ApplicationState::{
			ApplicationState::ApplicationStateApplicationState as ApplicationState,
			ConnectionInfo::ApplicationStateConnectionInfo as ConnectionInfo,
			ConnectionType::ApplicationStateConnectionType as ConnectionType,
			ServiceStatus::ApplicationStateServiceStatus as ServiceStatus,
		},
		Configuration::AirConfiguration::ConfigurationAirConfiguration as AirConfig,
		HealthCheck::{
			Contract::{
				HealthCheckLevel::ContractHealthCheckLevel as HealthCheckLevel,
				HealthStatus::ContractHealthStatus as HealthStatus,
				RecoveryActionType::ContractRecoveryActionType as RecoveryActionType,
				RecoveryTrigger::ContractRecoveryTrigger as RecoveryTrigger,
			},
			Manager::HealthCheckManager::ManagerHealthCheckManager as HealthCheckManager,
			Record::{
				HealthCheckRecord::HealthCheckRecordRow,
				HealthStatistics::HealthStatisticsRow,
				PerformanceIndicators::RecordPerformanceIndicators as PerformanceIndicatorsBody,
				RecoveryAction::RecordRecoveryAction as RecoveryActionBody,
			},
		},
	};
}
