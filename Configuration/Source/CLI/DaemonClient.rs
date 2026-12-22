//! # CLI::DaemonClient: CLI-to-daemon client
//!
//! ## Contract
//!
//! - `DaemonClient::new(Address: String) -> Self` and `WithTimeout(Address,
//!   TimeoutSecs) -> Self`: store the daemon address with a 30 s default or
//!   custom timeout.
//! - `Execute*` methods return typed responses for status, restart, config,
//!   metrics, logs and debug commands; `IsDaemonRunning() -> bool` reports
//!   daemon availability.
//! - `MUST` use the `ResponseTypes` structs and the `DiagnosticLevel` enum for
//!   status, metrics, logs, debug and config-get payloads; restart and config
//!   set/reload/show/validate return plain string, bool or JSON values.
//!
//! ## Limits
//!
//! - No IPC is performed: `address` and `timeout` are stored but never used;
//!   every method returns canned data and `Ok(...)`, and `IsDaemonRunning`
//!   always returns `true`.
//! - Service, tail, filter and config-path arguments are mostly ignored by the
//!   mock responses.
//! - Not used by `Binary`: the binary's CLI talks to the daemon through
//!   `AirServiceProvider` directly, so these mocks serve only the legacy
//!   `CLIHandler` facade.

use std::{collections::HashMap, time::Duration};

use chrono::Utc;

use super::{
	CommandTypes::DiagnosticLevel::Enum as DiagnosticLevel,
	ResponseTypes::{
		ConfigResponse::Struct as ConfigResponse,
		ConnectionInfo::Struct as ConnectionInfo,
		DaemonState::Struct as DaemonState,
		HealthCheckResponse::Struct as HealthCheckResponse,
		LogEntry::Struct as LogEntry,
		MetricsResponse::Struct as MetricsResponse,
		ServiceHealth::Enum as ServiceHealth,
		ServiceMetrics::Struct as ServiceMetrics,
		ServiceStatus::Struct as ServiceStatus,
		StatusResponse::Struct as StatusResponse,
	},
};

/// Daemon client for communicating with running Air daemon.
pub struct DaemonClient {

	/// Target daemon address; stored but not used by the mock methods.
	address:String,

	/// Connection timeout; stored but not used by the mock methods.
	timeout:Duration,
}

impl DaemonClient {

	/// Create a new daemon client.
	pub fn new(address:String) -> Self {
		Self { address, timeout:Duration::from_secs(30) }
	}

	/// Create a new daemon client with custom timeout.
	pub fn WithTimeout(address:String, timeout_secs:u64) -> Self {
		Self { address, timeout:Duration::from_secs(timeout_secs) }
	}

	/// Connect to daemon and execute status command.
	pub fn ExecuteStatus(
		&self,

		_service:Option<String>,
	) -> Result<StatusResponse, String> {
		// In production, this would connect via gRPC or Unix socket
		// For now, simulate a response
		Ok(StatusResponse {
			daemon_running:true,
			services:self.GetMockServices(),
			timestamp:Utc::now().to_rfc3339(),
			uptime_secs:3600,
			version:"0.0.1".to_string(),
		})
	}

	/// Connect to daemon and execute restart command
	pub fn ExecuteRestart(
		&self,

		service:Option<String>,

		force:bool,
	) -> Result<String, String> {
		Ok(match service {
			Some(s) => {
				format!("Service {} restarted (force: {})", s, force)
			},

			None => {
				format!("All services restarted (force: {})", force)
			},
		})
	}

	/// Connect to daemon and execute config get command
	pub fn ExecuteConfigGet(&self, key:&str) -> Result<ConfigResponse, String> {
		Ok(ConfigResponse {
			key:Some(key.to_string()),
			modified:Utc::now().to_rfc3339(),
			path:"/Air/config.json".to_string(),
			value:serde_json::json!("example_value"),
		})
	}

	/// Connect to daemon and execute config set command
	pub fn ExecuteConfigSet(
		&self,

		key:&str,

		value:&str,
	) -> Result<String, String> {
		Ok(format!("Configuration updated: {} = {}", key, value))
	}

	/// Connect to daemon and execute config reload command
	pub fn ExecuteConfigReload(&self, validate:bool) -> Result<String, String> {
		Ok(format!("Configuration reloaded (validate: {})", validate))
	}

	/// Connect to daemon and execute config show command
	pub fn ExecuteConfigShow(&self) -> Result<serde_json::Value, String> {
		Ok(serde_json::json!({
			"grpc": {
				"bind_address": "[::1]:50053",
				"max_connections": 100
			},
			"updates": {
				"auto_download": true,
				"auto_install": false
			}
		}))
	}

	/// Connect to daemon and execute config validate command
	pub fn ExecuteConfigValidate(
		&self,

		_path:Option<String>,
	) -> Result<bool, String> {
		Ok(true)
	}

	/// Connect to daemon and execute metrics command
	pub fn ExecuteMetrics(
		&self,

		_service:Option<String>,
	) -> Result<MetricsResponse, String> {
		Ok(MetricsResponse {
			active_connections:5,
			cpu_usage_percent:15.5,
			disk_available_mb:51200,
			disk_used_mb:1024,
			failed_requests:2,
			memory_available_mb:4096.0,
			memory_used_mb:512.0,
			processed_requests:1000,
			service_metrics:self.GetMockServiceMetrics(),
			timestamp:Utc::now().to_rfc3339(),
		})
	}

	/// Connect to daemon and execute logs command
	pub fn ExecuteLogs(
		&self,

		service:Option<String>,

		_tail:Option<usize>,

		_filter:Option<String>,
	) -> Result<Vec<LogEntry>, String> {
		// Return mock logs
		Ok(vec![LogEntry {
			timestamp:Utc::now(),
			level:"INFO".to_string(),
			service:service.clone(),
			message:"Daemon started successfully".to_string(),
			context:None,
		}])
	}

	/// Connect to daemon and execute debug dump-state command
	pub fn ExecuteDebugDumpState(
		&self,

		_service:Option<String>,
	) -> Result<DaemonState, String> {
		Ok(DaemonState {
			connections:vec![],
			plugin_state:serde_json::json!({}),
			services:HashMap::new(),
			timestamp:Utc::now(),
			uptime_secs:3600,
			version:"0.0.1".to_string(),
		})
	}

	/// Connect to daemon and execute debug dump-connections command
	pub fn ExecuteDebugDumpConnections(
		&self,
	) -> Result<Vec<ConnectionInfo>, String> {
		Ok(vec![])
	}

	/// Connect to daemon and execute debug health-check command
	pub fn ExecuteDebugHealthCheck(
		&self,

		_service:Option<String>,
	) -> Result<HealthCheckResponse, String> {
		Ok(HealthCheckResponse {
			overall_health_percentage:100.0,
			overall_healthy:true,
			services:HashMap::new(),
			timestamp:Utc::now().to_rfc3339(),
		})
	}

	/// Connect to daemon and execute debug diagnostics command
	pub fn ExecuteDebugDiagnostics(
		&self,

		level:DiagnosticLevel,
	) -> Result<serde_json::Value, String> {
		Ok(serde_json::json!({
			"checks": {
				"cpu": "ok",
				"disk": "ok",
				"memory": "ok"
			},
			"level": format!("{:?}", level),
			"timestamp": Utc::now().to_rfc3339()
		}))
	}

	/// Check if daemon is running
	pub fn IsDaemonRunning(&self) -> bool {
		// In production, check via socket connection or process check
		true
	}

	/// Get mock services for testing
	fn GetMockServices(&self) -> HashMap<String, ServiceStatus> {
		let mut services = HashMap::new();

		services.insert(
			"authentication".to_string(),

			ServiceStatus {
				error:None,
				health:ServiceHealth::Healthy,
				name:"authentication".to_string(),
				running:true,
				uptime_secs:3600,
			},
		);

		services.insert(
			"updates".to_string(),

			ServiceStatus {
				error:None,
				health:ServiceHealth::Healthy,
				name:"updates".to_string(),
				running:true,
				uptime_secs:3600,
			},
		);

		services.insert(
			"plugins".to_string(),

			ServiceStatus {
				error:None,
				health:ServiceHealth::Healthy,
				name:"plugins".to_string(),
				running:true,
				uptime_secs:3600,
			},
		);

		services
	}

	/// Get mock service metrics for testing
	fn GetMockServiceMetrics(&self) -> HashMap<String, ServiceMetrics> {
		let mut metrics = HashMap::new();

		metrics.insert(
			"authentication".to_string(),

			ServiceMetrics {
				average_latency_ms:12.5,
				name:"authentication".to_string(),
				p99_latency_ms:45.0,
				requests_failed:2,
				requests_success:498,
				requests_total:500,
			},
		);

		metrics.insert(
			"updates".to_string(),

			ServiceMetrics {
				average_latency_ms:25.0,
				name:"updates".to_string(),
				p99_latency_ms:100.0,
				requests_failed:0,
				requests_success:300,
				requests_total:300,
			},
		);

		metrics
	}
}
