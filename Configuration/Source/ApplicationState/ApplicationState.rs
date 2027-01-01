//! # ApplicationState::ApplicationState: Air's shared state
//!
//! ## Contract
//!
//! - `Struct { Configuration, ConfigurationPath, ConfigurationUpdateLock,
//!   BindAddress, MemoryLimitMb, CPULimitPercent, DiskLimitMb, ServiceStatus,
//!   ActiveRequest, Metrics, Resources, Connection, BackgroundTask }`: the live
//!   daemon state shared through `Arc`; the configuration, the effective bind
//!   address and the three resource caps are `RwLock`-guarded, maps are
//!   `BBTreeMap`, metrics and resources are `RwLock`-guarded,
//!   `UpdateConfiguration` serializes through a `Mutex`, background handles sit
//!   behind a `Mutex<Vec<...>>`, and `RestartNotify` carries the restart
//!   request from the gRPC service to `RunDaemon`.
//! - `New(Configuration: Arc<AirConfig>) -> Result<Self>`: seeds zeroed metrics
//!   and resources, empty maps and the six service names in `Starting` state.
//! - `RegisterConnection`: refuses empty IDs, protocol version 0, duplicate
//!   connection IDs and more than 10 Mountain connections per client
//!   (mechanism: `Result`, `AirError::Configuration`/`ResourceLimit`).
//! - `UpdateHeartbeat`, `RemoveConnection`, `UpdateRequestStatus`,
//!   `UpdateServiceStatus`, `UpdateConfiguration` and `SetResourceLimits`
//!   refuse empty required strings and out-of-range values (mechanism:
//!   `Result`, `AirError::Configuration`/`ResourceLimit`).
//! - `StopAllBackgroundTasks`: aborts and drains every stored `JoinHandle`;
//!   `RegisterBackgroundTask` stores handles so they can be aborted.
//! - `GetBindAddress`/`SetBindAddress`: read and record the effective gRPC bind
//!   address the server bound.
//! - `MUST` advance request counters only in `UpdateMetrics`; the counters
//!   start at zero.
//!
//! ## Limits
//!
//! - Classification: operational runtime state owner (holds `Arc`/`RwLock`/
//!   `Mutex`/`BBTreeMap` and background handles) - a mechanism around Container
//!   rows, not a Container row; `ActiveRequest` values are `RequestStatusRow`
//!   Container rows and the snapshot payloads (`ResourceUsage`,
//!   `PerformanceMetrics`, `ConnectionInfo`, `ConnectionHealthReport`) are
//!   boundary values preserved verbatim.
//! - No cross-map transaction: a reader scanning one map sees a consistent map,
//!   not a snapshot across maps.
//! - `GetNextMountainConnection` returns the first active Mountain entry, not a
//!   round-robin choice.
//! - `UpdateConfiguration` validates the patched configuration through
//!   `ConfigurationManager::ImportFromJSON`, persists it through
//!   `ConfigurationManager::SaveConfiguration` (to the explicit `--Config` path
//!   when one was recorded, else the default config path) and swaps the live
//!   configuration so later `GetConfiguration` calls and service reads observe
//!   it. `SetResourceLimits` stores the supplied caps (`None` leaves the
//!   existing cap unchanged) and `CheckResourceLimits` compares those caps
//!   against the last sampled resource usage.
//! - `ReplaceConfiguration` validates a configuration loaded by the hot-reload
//!   manager through `ConfigurationManager::ImportFromJSON` and swaps it into
//!   the live state without writing the file (the hot-reload manager already
//!   read the changed file).
//! - `UpdateConfiguration` stores a changed `grpc.bind_address`, and the
//!   daemon's startup bind selection uses `--Bind` when given, else the
//!   configured `gRPC.BindAddress`, else `DefaultBindAddress`; the running gRPC
//!   listener is not rebound, so a bind-address change takes effect on restart.
//!   `BindAddress` records the address the server actually bound and is what
//!   the gRPC health probe uses. Limits are checked only when a caller asks
//!   `CheckResourceLimits`; no background task samples or enforces them.
//! - The downloader re-reads the live `Downloader` section for its cache
//!   directory, HTTP timeout and per-download retry/timeout settings; the
//!   updater re-reads `Updates.Channel` and the check interval; the
//!   authentication service re-reads `Authentication.CredentialsPath` before
//!   credentials operations. Logging, the update cache/staging directories and
//!   the downloader concurrency limiter still use their startup values.
//! - `UpdateResourceUsage` samples memory and CPU only (CPU sampling sleeps one
//!   second) and leaves disk and network figures unchanged.

#[path = "ApplicationState/New.rs"]
pub mod New;

#[path = "ApplicationState/Register.rs"]
pub mod Register;

#[path = "ApplicationState/Get.rs"]
pub mod Get;

#[path = "ApplicationState/Update.rs"]
pub mod Update;

/// Application state structure
#[derive(Debug)]
pub struct ApplicationStateApplicationState {

	/// Live configuration; `UpdateConfiguration` replaces the stored value.
	pub Configuration:Arc<RwLock<AirConfig>>,

	/// Explicit configuration file path from `--Config`, when one was
	/// supplied.
	pub ConfigurationPath:Arc<RwLock<Option<String>>>,

	/// Serializes `UpdateConfiguration` read-modify-write cycles.
	pub ConfigurationUpdateLock:Arc<Mutex<()>>,

	/// Effective gRPC bind address the server actually bound.
	pub BindAddress:Arc<RwLock<String>>,

	/// Configured memory cap in MB; `None` means unlimited.
	pub MemoryLimitMb:Arc<RwLock<Option<u64>>>,

	/// Configured CPU cap as a percentage; `None` means unlimited.
	pub CPULimitPercent:Arc<RwLock<Option<f64>>>,

	/// Configured disk cap in MB; `None` means unlimited.
	pub DiskLimitMb:Arc<RwLock<Option<u64>>>,

	/// Service status tracking
	pub ServiceStatus:Arc<BBTreeMap<String, ServiceStatus>>,

	/// Active request tracking
	pub ActiveRequest:Arc<BBTreeMap<String, RequestStatusRow>>,

	/// Performance metrics
	pub Metrics:Arc<RwLock<PerformanceMetrics>>,

	/// Resource usage tracking
	pub Resources:Arc<RwLock<ResourceUsage>>,

	/// Connection tracking for Mountain clients
	pub Connection:Arc<BBTreeMap<String, ConnectionInfo>>,

	/// Background task management
	pub BackgroundTask:Arc<Mutex<Vec<tokio::task::JoinHandle<()>>>>,

	/// Restart request signalled by the gRPC `restart` handler and awaited by
	/// `RunDaemon` after the graceful shutdown sequence.
	pub RestartNotify:Arc<Notify>,
}

use std::sync::Arc;

use bbtree::BBTreeMap;

use tokio::sync::{Mutex, Notify, RwLock};

use systemstat::{Platform, System};

use crate::{
	AirError,
	ApplicationState::{
		ConnectionHealthReport::ApplicationStateConnectionHealthReport as ConnectionHealthReport,
		ConnectionInfo::ApplicationStateConnectionInfo as ConnectionInfo,
		ConnectionType::ApplicationStateConnectionType as ConnectionType,
		PerformanceMetrics::ApplicationStatePerformanceMetrics as PerformanceMetrics,
		RequestState::ApplicationStateRequestState as RequestState,
		RequestStatus::RequestStatusRow as RequestStatusRow,
		ResourceUsage::ApplicationStateResourceUsage as ResourceUsage,
		ServiceStatus::ApplicationStateServiceStatus as ServiceStatus,
	},
	Configuration::{
		AirConfiguration::ConfigurationAirConfiguration as AirConfig,
		ConfigurationManager,
	},
	Result,
	Utility,
	dev_log,
};
