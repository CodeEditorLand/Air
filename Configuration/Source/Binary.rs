//! # LibraryAir::Binary: Air daemon entry point
//!
//! ## Contract
//!
//! - `main() -> Result<(), Box<dyn std::error::Error + Send + Sync>>`: runs
//!   `Daemon::RunDaemon::Fn` on the Tokio runtime.
//! - `Daemon::RunDaemon::Fn()`: initialises telemetry, parses arguments first
//!   (CLI commands initialise environment-only logging and exit), validates the
//!   environment, initialises metrics/tracing, loads configuration under a 10 s
//!   timeout, initialises logging from `Logging.FilePath`, `Logging.Level` and
//!   rotation settings, acquires the daemon lock, initialises application state
//!   and the authentication, update, download and indexing services under
//!   timeouts, starts `ConfigHotReload` file watching and applies live reloads
//!   to `ApplicationState`, registers health checks, binds the Vine gRPC API on
//!   `--Bind` when given, else the configured `gRPC.BindAddress`, else
//!   `DefaultBindAddress` (port 50053; Cocoon port 50052 is only printed)
//!   through `Vine::Server::SpawnBindTaskWithShutdown::Fn` (route-aware
//!   `Route::Assert_Bind`, then `ConnectionLimit::Limit` with
//!   `Vine::Server::Constants::MaxConnections::Const` and
//!   `ConnectionTimeout::Const`), spawns connection and health monitors, writes
//!   the daemon state file (`<config_dir>/Air/daemon-state.json` with bind
//!   address and config path), then waits for SIGINT/SIGTERM or a restart
//!   request and stops the server with a 30 s timeout, aborts background tasks,
//!   stops services, logs statistics, releases the lock, removes the state file
//!   and, after a restart request, spawns the same executable with the same
//!   arguments.
//! - `ParseArguments()`: parses the PascalCase verb surface with
//!   `CLI::Root::CLIRootRow::parse` and maps the verb through `CLI::Run::Fn` to
//!   `(config_path, bind_address, optional_command)`; `None` and `Start` yield
//!   the daemon options, every other verb yields the command to execute.
//! - `CLI::HandleCommand::Fn(Command) -> Result<(), Box<dyn
//!   std::error::Error>>`: validates the command; `status` and `metrics`
//!   connect to the Vine gRPC endpoint through `AirServiceProvider` with a 5 s
//!   timeout, call `HealthCheck`/`GetStatus` and print the daemon's real
//!   version, uptime, request counters, response time, memory and CPU as text
//!   or JSON, returning `Err` when the daemon is unreachable; `config get`
//!   reads a `<section>.<key>` (or searches every section for a bare key),
//!   `config set` sends one `<section>.<key>` update, `config show` reads every
//!   section and `config reload` loads the config file recorded in the daemon
//!   state (or the default path), validates it and pushes each section through
//!   `UpdateConfiguration`; `logs` reads the last `--Tail` lines of
//!   `AIR_LOG_FILE`, the newest log file in `AIR_LOG_DIR` or the configured
//!   `Logging.FilePath` (falling back to the newest daily `<prefix>.<date>`
//!   file beside the prefix), applies the optional filter/service substrings
//!   and follows appended lines with `--Follow` until Ctrl+C; `debug
//!   health-check` calls the `HealthCheck` RPC plus `GetStatus`,
//!   `GetResourceUsage` and the four service `enabled` flags; `config validate`
//!   loads the file through `ConfigurationManager` (schema and value
//!   validation) and fails on a missing or invalid file; `debug dump-state` and
//!   `debug dump-connections` load the configuration, build an
//!   `ApplicationState` from it and print service statuses, metrics, resources
//!   and the connection report or connection list as text or JSON
//!   (`dump-connections` accepts only `json` or `text`); `restart` calls the
//!   `Restart` RPC: an empty service asks the daemon to shut down and relaunch
//!   and returns success, while a named service is refused by the daemon
//!   (mechanism: `Result`).
//! - `CLI::AttemptDaemonConnectionWithRetry::Fn(max_retries,
//!   initial_delay_ms)`: tries a 5 s-timeout TCP connect to
//!   `ResolveDaemonAddress` up to `max_retries + 1` times with exponential
//!   backoff; refuses with `Err` when all attempts fail (mechanism: `Result`).
//! - `MetricsExport::HandleMetricsRequest::Fn() -> String`: exports
//!   `Metrics::GetMetrics` output with `catch_unwind`, returning a `# ERROR:`
//!   line on failure or output larger than 10 MB.
//!
//! ## Limits
//!
//! - No circuit breakers: retry applies only to the daemon connection check.
//! - `restart` relaunches the same executable with the same arguments after a
//!   graceful shutdown; a named service restarts that service in place
//!   (`authentication`/`updates`/`downloader` restart their background task,
//!   `indexing` recovers the index store) and an unknown service name is
//!   refused. The CLI returns once the daemon accepts the request and does not
//!   wait for the relaunched daemon to become reachable, and a failed relaunch
//!   spawn is logged to stderr, `tracing` and `dev_log` (the daemon stays
//!   stopped). `config reload` reads the config path recorded in the daemon
//!   state file (or the default path) and re-applies each section through
//!   `UpdateConfiguration`; the daemon validates and persists each section, so
//!   a later section that fails validation aborts the reload after earlier
//!   sections were applied.
//! - `logs` treats `--Service` as a case-insensitive substring filter on the
//!   same log lines; there is no per-service log file or log RPC.
//! - `status` and `metrics` report the daemon's single global snapshot: the
//!   Vine API exposes no per-service status or metrics, so a `service` argument
//!   only adds a note. `metrics` reads the snapshot from `GetStatus` because
//!   `AirClient::GetMetrics` maps keys the daemon does not emit.
//! - `config validate` and the file read/validation step of `config reload` run
//!   in the CLI process; `debug dump-state` and `debug dump-connections` also
//!   run there and build a fresh `ApplicationState`, so they report initial
//!   service statuses, zeroed counters and no connections rather than the live
//!   daemon's.
//! - CLI commands resolve the daemon address from `AIR_DAEMON_ADDRESS`, then
//!   the state file written by the running daemon, then the configured
//!   `gRPC.BindAddress` (with the recorded `--Config` path), then
//!   `DefaultBindAddress`. The state file is removed on shutdown; a stale state
//!   file from a crashed daemon is detected by a short TCP reachability probe,
//!   removed, and the resolution falls through to the configured address.
//! - A hot-reloaded `gRPC.BindAddress` change is applied to the live
//!   configuration and requests a daemon restart so the gRPC server rebinds to
//!   the new address; the change is also logged. If the daemon was started with
//!   an explicit `--Bind`, that CLI argument still wins on relaunch.
//! - `Logging.ConsoleEnabled` is live: it gates `dev_log!` output immediately
//!   at startup and after each successful hot reload. `Logging.FilePath`,
//!   `Logging.Level` and rotation changes made through hot reload still require
//!   a daemon restart. `AIR_LOG_FILE`, `AIR_LOG_DIR` and `RUST_LOG` remain
//!   explicit environment overrides; configured rotation is daily with
//!   compression disabled and size/retention limits from
//!   `Logging.MaxFileSizeMb`/`MaxFiles`.
//! - `ValidateConfiguration` resolves the effective gRPC bind address (the
//!   `--Bind` override when given, else the configured `gRPC.BindAddress`, else
//!   `DefaultBindAddress`) to a socket address before boot proceeds and returns
//!   an error when it cannot be parsed or resolved; `ValidateEnvironment`
//!   rejects an empty `HOME` when set and requires the platform temporary
//!   directory to be writable.
//! - `MetricsExport::HandleMetricsRequest::Fn` is not called from `RunDaemon`
//!   and no `/metrics` endpoint is started here.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables,
	unused_assignments,
	unused_mut,
	clippy::single_match,
	clippy::collapsible_match,
	clippy::match_like_matches_macro,
	clippy::needless_match,
	clippy::question_mark,
	clippy::tabs_in_doc_comments,
	clippy::unnecessary_lazy_evaluations
)]

// =============================================================================
// Module tree
// =============================================================================

#[macro_use]
#[path = "Binary/Trace.rs"]
mod Trace;

// The `A!` lexeme macro is generated by `L!` in `Template.rs` as a crate-local
// `macro_rules!`, so the binary crate includes the same authored definition
// (not a copy) to bring `A!` into scope for its support modules.
#[macro_use]
#[path = "Template.rs"]
mod Template_Macro;

#[path = "Binary/Support.rs"]
mod Support;

#[cfg(test)]
#[path = "Binary/Test.rs"]
mod Test;

// =============================================================================
// Daemon Application Entry Point
// =============================================================================

/// Entry point: runs `Daemon::RunDaemon::Fn` on the Tokio runtime and
/// propagates its error.
#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
	let Outcome = Support::Daemon::RunDaemon::Fn().await;

	LibraryAir::Logging::ContextLogger::Context::ShutdownLogger::Fn();

	Outcome
}

use std::{
	env,
	net::SocketAddr,
	path::{Path, PathBuf},
	sync::Arc,
	time::Duration,
};

extern crate LibraryAir;

use LibraryAir::{
	ApplicationState::ConnectionType::ApplicationStateConnectionType as ConnectionType,
	Authentication::AuthenticationService::AuthenticationAuthenticationService as AuthenticationService,
	CLI::{
		CommandTypes::{
			Command::CommandTypesCommandEnum as Command,
			ConfigCommand::ConfigurationCommand as ConfigCommand,
			DebugCommand::CommandTypesDebugCommand as DebugCommand,
		},
		OutputFormatter::CLIOutputFormatter as OutputFormatter,
		Root::CLIRootRow as CLIRoot,
		Run::{Fn as RunCLI, Outcome::RunOutcomeEnum as CLIOutcome},
	},
	Client::AirServiceProvider::ClientAirServiceProvider as AirServiceProvider,
	Configuration::{
		AirConfiguration::ConfigurationAirConfiguration,
		ConfigurationConfigurationManager,
		ConfigurationManager,
		HotReload::Config::ConfigHotReload::ConfigurationHotReload as ConfigHotReload,
	},
	Daemon::DaemonManager::DaemonDaemonManager as DaemonManager,
	DefaultBindAddress,
	DefaultConfigFile,
	Downloader::DownloadManager::DownloaderDownloadManager as DownloadManager,
	HealthCheck::{
		Contract::HealthCheckLevel::ContractHealthCheckLevel as HealthCheckLevel,
		Manager::HealthCheckManager::ManagerHealthCheckManager as HealthCheckManager,
		Record::HealthStatistics::RecordHealthStatistics as HealthStatistics,
	},
	Indexing::FileIndexer::FileIndexer::FileIndexerFileIndexer as FileIndexer,
	Logging::LogRotationConfig::{
		LogRotation::LogRotationConfigurationLogRotation as LogRotation,
		LogRotationConfig::LogRotationConfiguration as LogRotationConfig,
	},
	Metrics,
	ProtocolVersion,
	Tracing,
	Updates::Manager::UpdateManager::ManagerUpdateManager as UpdateManager,
	Version,
	Vine::{
		Generated::air::air_service_server::AirServiceServer,
		Server::AirVinegRPCService::ServerAirVinegRPCService as AirVinegRPCService,
	},
	dev_log,
};
use clap::Parser;
use tokio::{signal, time::interval};
// Import types from Air (the crate root)
use LibraryAir::ApplicationState::ApplicationState::ApplicationStateApplicationState as AppState;
