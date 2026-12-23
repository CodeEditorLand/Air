//! # LibraryAir::Binary: Air daemon entry point
//!
//! ## Contract
//!
//! - `main() -> Result<(), Box<dyn std::error::Error + Send + Sync>>`: runs
//!   `RunDaemon` on the Tokio runtime.
//! - `RunDaemon()`: initialises telemetry, parses arguments first (CLI commands
//!   initialise environment-only logging and exit), validates the environment,
//!   initialises metrics/tracing, loads configuration under a 10 s timeout,
//!   initialises logging from `Logging.FilePath`, `Logging.Level` and rotation
//!   settings, acquires the daemon lock, initialises application state and the
//!   authentication, update, download and indexing services under timeouts,
//!   starts `ConfigHotReload` file watching and applies live reloads to
//!   `ApplicationState`, registers health checks, binds the Vine gRPC API on
//!   `--Bind` when given, else the configured `gRPC.BindAddress`, else
//!   `DefaultBindAddress` (port 50053; Cocoon port 50052 is only printed)
//!   through `Vine::Server::SpawnBindTaskWithShutdown::Fn` (route-aware
//!   `Route::Assert_Bind`, then `ConnectionLimit::Limit` with
//!   `Vine::Server::Constants::MaxConnections` and `ConnectionTimeout`), spawns
//!   connection and health monitors, writes the daemon state file
//!   (`<config_dir>/Air/daemon-state.json` with bind address and config path),
//!   then waits for SIGINT/SIGTERM or a restart request and stops the server
//!   with a 30 s timeout, aborts background tasks, stops services, logs
//!   statistics, releases the lock, removes the state file and, after a restart
//!   request, spawns the same executable with the same arguments.
//! - `ParseArguments()`: parses the PascalCase verb surface with
//!   `CLI::Root::Struct::parse` and maps the verb through `CLI::Run::Fn` to
//!   `(config_path, bind_address, optional_command)`; `None` and `Start` yield
//!   the daemon options, every other verb yields the command to execute.
//! - `HandleCommand(Command) -> Result<(), Box<dyn std::error::Error>>`:
//!   validates the command; `status` and `metrics` connect to the Vine gRPC
//!   endpoint through `AirServiceProvider` with a 5 s timeout, call
//!   `HealthCheck`/`GetStatus` and print the daemon's real version, uptime,
//!   request counters, response time, memory and CPU as text or JSON, returning
//!   `Err` when the daemon is unreachable; `config get` reads a
//!   `<section>.<key>` (or searches every section for a bare key), `config set`
//!   sends one `<section>.<key>` update, `config show` reads every section and
//!   `config reload` loads the config file recorded in the daemon state (or the
//!   default path), validates it and pushes each section through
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
//! - `AttemptDaemonConnectionWithRetry(max_retries, initial_delay_ms)`: tries a
//!   5 s-timeout TCP connect to `ResolveDaemonAddress` up to `max_retries + 1`
//!   times with exponential backoff; refuses with `Err` when all attempts fail
//!   (mechanism: `Result`).
//! - `HandleMetricsRequest() -> String`: exports `Metrics::GetMetrics` output
//!   with `catch_unwind`, returning a `# ERROR:` line on failure or output
//!   larger than 10 MB.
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
//! - `ValidateConfiguration` only logs and always returns `Ok(())`;
//!   `ValidateEnvironment` rejects an empty `HOME` when set and requires the
//!   platform temporary directory to be writable.
//! - `HandleMetricsRequest` is not called from `RunDaemon` and no `/metrics`
//!   endpoint is started here.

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

use std::{
	collections::HashMap,
	env,
	net::SocketAddr,
	path::{Path, PathBuf},
	sync::Arc,
	time::Duration,
};

use LibraryAir::dev_log;
use clap::Parser;
use tokio::{signal, time::interval};
// Import types from Air (the crate root)
use LibraryAir::{
	ApplicationState::ApplicationState::Struct as AppState,
	ApplicationState::ConnectionType::Enum as ConnectionType,
	Authentication::AuthenticationService::AuthenticationService,
	CLI::CommandTypes::Command::Enum as Command,
	CLI::CommandTypes::ConfigCommand::Enum as ConfigCommand,
	CLI::CommandTypes::DebugCommand::Enum as DebugCommand,
	CLI::OutputFormatter::OutputFormatter,
	CLI::Root::Struct as CliRoot,
	CLI::Run::Fn as RunCli,
	CLI::Run::Outcome::Enum as CliOutcome,
	Client::AirServiceProvider::AirServiceProvider,
	Configuration::{
		AirConfiguration::Struct,
		ConfigurationManager,
		HotReload::ConfigHotReload,
	},
	Daemon::DaemonManager::DaemonManager,
	DefaultBindAddress,
	DefaultConfigFile,
	Downloader::DownloadManager::Struct as DownloadManager,
	HealthCheck::HealthCheckLevel::Enum as HealthCheckLevel,
	HealthCheck::HealthCheckManager::HealthCheckManager,
	HealthCheck::HealthStatistics::HealthStatistics,
	Indexing::FileIndexer::FileIndexer,
	Logging,
	Logging::LogRotationConfig::{LogRotation, LogRotationConfig},
	Metrics,
	ProtocolVersion,
	Tracing,
	Updates::UpdateManager::UpdateManager,
	Version,
	Vine::Generated::air::air_service_server::AirServiceServer,
	Vine::Server::AirVinegRPCService,
};

// =============================================================================
// Debug Helpers
// =============================================================================

/// Logs a checkpoint message at lifecycle level with context tracking
macro_rules! Trace {

    ($($arg:tt)*) => {{

        dev_log!("lifecycle", $($arg)*);
    }};
}

/// Shutdown signal handler for graceful termination
///
/// Waits for either Ctrl+C (SIGINT) or SIGTERM signals to initiate graceful
/// shutdown, and then initiates the shutdown sequence. It has no wall-clock
/// deadline: the wait ends when a signal arrives or a handler cannot be
/// installed; a failed installation ends that arm rather than starting a timer.
///
/// # FUTURE Enhancements
/// - Add configurable shutdown timeout (currently infinite)
/// - Implement signal handling for SIGHUP (reload config)
/// - Add Windows-specific signal handling beyond Ctrl+C
/// - Implement graceful timeout with pending operation completion
async fn WaitForShutdownSignal() {
	dev_log!("lifecycle", "[Shutdown] Waiting for termination signal...");

	let ctrl_c = async {
		match signal::ctrl_c().await {
			Ok(()) => {
				dev_log!("lifecycle", "[Shutdown] Received Ctrl+C signal")
			},

			Err(e) => {
				dev_log!(
					"lifecycle",
					"error: [Shutdown] Failed to install Ctrl+C handler: {}",
					e
				)
			},
		}
	};

	#[cfg(unix)]
	let terminate = async {
		match signal::unix::signal(signal::unix::SignalKind::terminate()) {
			Ok(mut sig) => {
				sig.recv().await;

				dev_log!("lifecycle", "[Shutdown] Received SIGTERM signal");
			},

			Err(e) => {
				dev_log!(
					"lifecycle",
					"error: [Shutdown] Failed to install signal handler: {}",
					e
				)
			},
		}
	};

	#[cfg(not(unix))]
	let terminate = std::future::pending::<()>();

	tokio::select! {

		_ = ctrl_c => {},

		_ = terminate => {},
	}

	dev_log!(
		"lifecycle",
		"[Shutdown] Signal received, initiating graceful shutdown"
	);
}

/// Resolved logging settings for one process.
struct LoggingSettings {
	/// Whether to use the JSON tracing format.
	json_output:bool,

	/// Resolved log file path, if any.
	file_path:Option<String>,

	/// Configured log level; `None` falls back to `RUST_LOG` plus `INFO`.
	level:Option<String>,

	/// Rotation policy derived from the configuration, when a file path is
	/// resolved.
	rotation:Option<LogRotationConfig>,
}

/// Resolve logging settings from the environment and, when available, the
/// loaded configuration.
///
/// File path precedence is `AIR_LOG_FILE`, then `AIR_LOG_DIR`, then the
/// configured `Logging.FilePath` (expanded and with its parent directory
/// created). `RUST_LOG` wins over `Logging.Level`; the rotation policy uses
/// `Logging.MaxFileSizeMb`/`MaxFiles` with daily rotation and compression off
/// so rotated files stay readable by the `Logs` command.
fn ResolveLoggingSettings(Config:Option<&Struct>) -> LoggingSettings {
	// Validate environment variables
	let json_output = match std::env::var("AIR_LOG_JSON") {
		Ok(val) if !val.is_empty() => {
			let normalized = val.to_lowercase();

			if normalized != "true" && normalized != "false" {
				eprintln!(
					"Warning: Invalid AIR_LOG_JSON value '{}', expected \
					 'true' or 'false'. Using default: false",
					val
				);

				false
			} else {
				normalized == "true"
			}
		},

		Ok(_) => false,

		Err(_) => false,
	};

	// Validate log file path exists and is writable
	let mut log_file_path =
		std::env::var("AIR_LOG_FILE").ok().and_then(|path| {
			if path.is_empty() {
				None
			} else {
				// Check if directory exists for the log file
				match std::path::PathBuf::from(&path).parent() {
					Some(parent) => {
						if parent.as_os_str().is_empty() {
							// No parent directory, use current directory
							Some(path)
						} else if parent.exists() {
							Some(path)
						} else {
							eprintln!(
								"Warning: Log file directory does not exist: \
								 {}. Logging to stdout only.",
								parent.display()
							);

							None
						}
					},

					None => Some(path),
				}
			}
		});

	// Mountain passes AIR_LOG_DIR rather than AIR_LOG_FILE. When no explicit
	// file is configured, write the daily log under that directory.
	if log_file_path.is_none() {
		if let Ok(Directory) = std::env::var("AIR_LOG_DIR") {
			if !Directory.is_empty() {
				let DirectoryPath = std::path::PathBuf::from(&Directory);

				if !DirectoryPath.exists() {
					if let Err(e) = std::fs::create_dir_all(&DirectoryPath) {
						eprintln!(
							"Warning: Could not create log directory {}: \
							 {}. Logging to stdout only.",
							DirectoryPath.display(),
							e
						);
					} else {
						log_file_path = Some(
							DirectoryPath.join("Air.log").display().to_string(),
						);
					}
				} else {
					log_file_path = Some(
						DirectoryPath.join("Air.log").display().to_string(),
					);
				}
			}
		}
	}

	// Fall back to the configured Logging.FilePath when the environment does
	// not name a log file. Create its parent directory so the configured
	// default (`~/.Air/logs/Air.log`) works on a fresh profile.
	if log_file_path.is_none() {
		if let Some(Config) = Config {
			if let Some(ConfiguredPath) = Config.Logging.FilePath.as_ref() {
				let ConfiguredPath = ConfiguredPath.trim();

				if !ConfiguredPath.is_empty() {
					match ConfigurationManager::Struct::ExpandPath(
						ConfiguredPath,
					) {
						Ok(Expanded) => {
							if let Some(Parent) = Expanded.parent() {
								if !Parent.as_os_str().is_empty() {
									if let Err(e) =
										std::fs::create_dir_all(Parent)
									{
										eprintln!(
											"Warning: Could not create log \
											 directory {}: {}",
											Parent.display(),
											e
										);
									}
								}
							}

							log_file_path =
								Some(Expanded.display().to_string());
						},

						Err(e) => {
							eprintln!(
								"Warning: Invalid Logging.FilePath '{}': \
								 {}. Logging to stdout only.",
								ConfiguredPath, e
							);
						},
					}
				}
			}
		}
	}

	// An explicit RUST_LOG keeps the environment-filter behavior; otherwise
	// apply the configured level.
	let level = if std::env::var("RUST_LOG")
		.ok()
		.map(|Value| !Value.trim().is_empty())
		.unwrap_or(false)
	{
		None
	} else {
		Config
			.map(|Config| Config.Logging.Level.clone())
			.filter(|Level| !Level.trim().is_empty())
	};

	// Build a rotation policy only when a configuration and a file path are
	// available.
	let rotation = match (Config, log_file_path.as_ref()) {
		(Some(Config), Some(LogPath)) => {
			let LogPathBuf = Path::new(LogPath);

			let Directory = LogPathBuf
				.parent()
				.filter(|Parent| !Parent.as_os_str().is_empty())
				.unwrap_or_else(|| Path::new("."))
				.display()
				.to_string();

			let Prefix = LogPathBuf
				.file_name()
				.and_then(|Name| Name.to_str())
				.unwrap_or("Air.log")
				.to_string();

			Some(LogRotationConfig {
				Compress:false,

				LogDirectory:Directory,

				LogFilePrefix:Prefix,

				MaxFileSizeBytes:(Config.Logging.MaxFileSizeMb as u64)
					.max(1)
					.saturating_mul(1024 * 1024),

				MaxFiles:Config.Logging.MaxFiles as usize,

				Rotation:LogRotation::Daily,
			})
		},

		_ => None,
	};

	LoggingSettings { file_path:log_file_path, json_output, level, rotation }
}

/// Initialize logging from the environment only; used for CLI commands and as
/// the fallback when no configuration is available.
fn InitializeLogging() { InitializeLoggingWithConfig(None); }

/// Initialize logging from the environment and, when supplied, the loaded
/// configuration.
///
/// The configured `Logging.FilePath`, `Logging.Level` and rotation settings
/// are applied through the context logger; `AIR_LOG_FILE`, `AIR_LOG_DIR` and
/// `RUST_LOG` remain explicit environment overrides.
fn InitializeLoggingWithConfig(Config:Option<&Struct>) {
	let Settings = ResolveLoggingSettings(Config);

	let log_result = match Settings.rotation.clone() {
		Some(Rotation) => {
			Logging::ContextLogger::InitializeLoggerWithRotationAndLevel(
				Settings.json_output,
				Settings.file_path.clone(),
				Rotation,
				Settings.level.clone(),
				None,
			)
		},

		None => {
			Logging::ContextLogger::InitializeLoggerWithLevel(
				Settings.json_output,
				Settings.file_path.clone(),
				Settings.level.clone(),
			)
		},
	};

	match log_result {
		Ok(_) => {
			dev_log!(
				"lifecycle",
				"[Boot] Logging initialized - JSON: {}, Level: {}, Output: {}",
				Settings.json_output,
				Settings
					.level
					.clone()
					.unwrap_or_else(|| "env/default".to_string()),
				(match &Settings.file_path {
					Some(path) => format!("file: {}", path),

					None => "stdout/stderr".to_string(),
				})
			);
		},

		Err(e) => {
			// Fallback: ensure we can at least log errors to stderr
			eprintln!("[ERROR] Failed to initialize structured logging: {}", e);

			eprintln!("[ERROR] Logging will fall back to stderr-only output");
		},
	}
}

/// Path of the daemon runtime state file, `<config_dir>/Air/daemon-state.json`.
fn DaemonStateFilePath() -> Option<PathBuf> {
	dirs::config_dir()
		.map(|Directory| Directory.join("Air").join("daemon-state.json"))
}

/// Read and parse the daemon state file, returning `None` when it is missing
/// or malformed.
fn ReadDaemonState() -> Option<serde_json::Value> {
	let Path = DaemonStateFilePath()?;

	let Content = std::fs::read_to_string(&Path).ok()?;

	serde_json::from_str(&Content).ok()
}

/// Return the configuration path recorded by the running daemon, if any.
fn DaemonConfigPathFromState() -> Option<String> {
	ReadDaemonState().and_then(|State| {
		State
			.get("config_path")
			.and_then(|Value| Value.as_str())
			.map(|Value| Value.trim().to_string())
			.filter(|Value| !Value.is_empty())
	})
}

/// Record the daemon's effective bind address and configuration path so CLI
/// invocations can find a daemon started with `--Bind` or `--Config`.
fn WriteDaemonState(BindAddress:&str, ConfigPath:Option<&str>) {
	let Some(Path) = DaemonStateFilePath() else {
		return;
	};

	if let Some(Parent) = Path.parent() {
		if let Err(e) = std::fs::create_dir_all(Parent) {
			dev_log!(
				"lifecycle",
				"warn: [State] Failed to create state directory {}: {}",
				Parent.display(),
				e
			);

			return;
		}
	}

	let ConfigPath = ConfigPath.map(|ConfigPath| {
		let ConfigPath = PathBuf::from(ConfigPath);

		if ConfigPath.is_absolute() {
			ConfigPath.display().to_string()
		} else {
			std::env::current_dir()
				.map(|Directory| Directory.join(&ConfigPath))
				.unwrap_or(ConfigPath)
				.display()
				.to_string()
		}
	});

	let Content = serde_json::json!({
		"bind_address": BindAddress,
		"config_path": ConfigPath,
		"pid": std::process::id(),
		"started_at": chrono::Utc::now().to_rfc3339(),
	});

	if let Err(e) = std::fs::write(
		&Path,
		serde_json::to_string_pretty(&Content)
			.unwrap_or_else(|_| "{}".to_string()),
	) {
		dev_log!(
			"lifecycle",
			"warn: [State] Failed to write daemon state {}: {}",
			Path.display(),
			e
		);
	}
}

/// Remove the daemon runtime state file on shutdown; missing files are
/// ignored.
fn RemoveDaemonState() {
	if let Some(Path) = DaemonStateFilePath() {
		let _ = std::fs::remove_file(Path);
	}
}

/// Resolve the address CLI commands should connect to.
///
/// Precedence: `AIR_DAEMON_ADDRESS`, the running daemon's state file, the
/// configured `gRPC.BindAddress` (with the recorded `--Config` path when
/// available), then `DefaultBindAddress`. A wildcard bind address (`0.0.0.0`
/// or `[::]`) is mapped to the matching loopback address for the client.
async fn ResolveDaemonAddress() -> String {
	if let Ok(Address) = env::var("AIR_DAEMON_ADDRESS") {
		let Address = Address.trim();

		if !Address.is_empty() {
			return NormalizeClientAddress(Address);
		}
	}

	let mut StateConfigPath:Option<String> = None;

	if let Some(State) = ReadDaemonState() {
		StateConfigPath = State
			.get("config_path")
			.and_then(|Value| Value.as_str())
			.map(|Value| Value.trim().to_string())
			.filter(|Value| !Value.is_empty());

		if let Some(Address) =
			State.get("bind_address").and_then(|Value| Value.as_str())
		{
			let Address = Address.trim();

			if !Address.is_empty() {
				let Normalized = NormalizeClientAddress(Address);

				if DaemonReachable(&Normalized).await {
					return Normalized;
				}

				// Stale state file from a crashed daemon: drop it so later
				// invocations do not keep probing the dead address.
				if let Some(Path) = DaemonStateFilePath() {
					let _ = std::fs::remove_file(Path);
				}
			}
		}
	}

	let ConfigPath = StateConfigPath.or_else(DaemonConfigPathFromState);

	if let Ok(Manager) = ConfigurationManager::New(ConfigPath) {
		if let Ok(Config) = Manager.LoadConfiguration().await {
			let Address = Config.gRPC.BindAddress.trim();

			if !Address.is_empty() {
				return NormalizeClientAddress(Address);
			}
		}
	}

	DefaultBindAddress.to_string()
}

/// Whether a daemon accepts a TCP connection at `Address` within 300 ms.
async fn DaemonReachable(Address:&str) -> bool {
	match tokio::time::timeout(
		Duration::from_millis(300),
		tokio::net::TcpStream::connect(Address),
	)
	.await
	{
		Ok(Ok(_)) => true,

		_ => false,
	}
}

/// Map a wildcard bind address to loopback for client connections; every other
/// address is returned trimmed and unchanged.
fn NormalizeClientAddress(Address:&str) -> String {
	let Address = Address.trim();

	if let Some(Port) = Address.strip_prefix("0.0.0.0:") {
		format!("127.0.0.1:{}", Port)
	} else if let Some(Port) = Address.strip_prefix("[::]:") {
		format!("[::1]:{}", Port)
	} else {
		Address.to_string()
	}
}

/// Handle CLI commands and print their output.
///
/// `Status` and `Metrics` connect to the daemon's Vine gRPC endpoint through
/// `AirServiceProvider` and print the real daemon snapshot; `Config` reads or
/// updates sections through the same gRPC endpoint (except `Validate`, which
/// loads the local file); `Logs` reads or follows the resolved log file;
/// `Debug::HealthCheck` calls the `HealthCheck` RPC and the status/resource
/// RPCs; `Debug::DumpState` and `Debug::DumpConnections` build a local
/// `ApplicationState` from the configuration file; `Debug::Diagnostics` runs a
/// basic TCP reachability check; `Restart` calls the daemon's `Restart` RPC
/// (whole-daemon when no service is named, per-service for authentication,
/// updates, downloader and indexing).
///
/// # Errors
///
/// Returns an error when validation fails, the daemon is unreachable for a
/// command that checks it, a parameter exceeds its bound, or the subcommand is
/// not implemented.
async fn HandleCommand(cmd:Command) -> Result<(), Box<dyn std::error::Error>> {
	// Validate command parameters before execution
	let validation_result = ValidateCommand(&cmd);

	match validation_result {
		Err(e) => {
			eprintln!("[ERROR] Command validation failed: {}", e);

			return Err(e.into());
		},

		Ok(_) => {},
	}

	match cmd {
		Command::Status { service, verbose, json } => {
			// Validate inputs
			match service {
				Some(ref svc) => {
					if svc.is_empty() || svc.len() > 64 {
						return Err(
							"Service name must be 1-64 characters".into()
						);
					}
				},

				None => {},
			}

			let provider = match ConnectDaemonProvider().await {
				Ok(provider) => provider,

				Err(e) => {
					println!("📊 Air Daemon Status");

					println!("");

					println!("  Overall: ❌ Daemon not running");

					println!("  Error: {}", e);

					println!("");

					println!("  To start the daemon, run: Air --daemon");

					return Err(
						format!("Cannot connect to daemon: {}", e).into()
					);
				},
			};

			let healthy = provider
				.Client()
				.HealthCheck()
				.await
				.map_err(|e| format!("Health check failed: {}", e))?;

			let status = provider.GetStatus().await.map_err(|e| {
				format!("Failed to retrieve daemon status: {}", e)
			})?;

			if json {
				println!(
					"{}",
					serde_json::to_string_pretty(&serde_json::json!({
						"active_requests": status.active_requests,
						"address": provider.Address(),
						"average_response_time": status.average_response_time,
						"cpu_usage_percent": status.cpu_usage_percent,
						"failed_requests": status.failed_requests,
						"healthy": healthy,
						"memory_usage_mb": status.memory_usage_mb,
						"reachable": true,
						"service": service,
						"successful_requests": status.successful_requests,
						"total_requests": status.total_requests,
						"uptime_seconds": status.uptime_seconds,
						"version": status.version,
					}))?
				);
			} else {
				if let Some(ref svc) = service {
					println!("📊 Status for service: {}", svc);

					println!("");
				} else {
					println!("📊 Air Daemon Status");

					println!("");
				}

				println!(
					"  Overall: {}",
					if healthy {
						"✅ Running (healthy)"
					} else {
						"⚠️  Running (unhealthy)"
					}
				);

				println!("  Version: {}", status.version);

				println!("  Uptime: {}s", status.uptime_seconds);

				println!(
					"  Requests: total={} successful={} failed={} active={}",
					status.total_requests,
					status.successful_requests,
					status.failed_requests,
					status.active_requests
				);

				println!(
					"  Average response time: {:.2} ms",
					status.average_response_time
				);

				println!(
					"  Resources: memory={:.2} MB cpu={:.2} %",
					status.memory_usage_mb, status.cpu_usage_percent
				);

				if let Some(ref svc) = service {
					println!("");

					println!(
						"  Note: the daemon reports a single global \
						 status; per-service status for '{}' is not \
						 exposed over gRPC",
						svc
					);
				}

				if verbose {
					println!("");

					println!("🔍 Verbose Information:");

					println!("  gRPC address: {}", provider.Address());

					println!("  Healthy: {}", healthy);

					println!("  Config file: {}", DefaultConfigFile);
				}
			}

			Ok(())
		},

		Command::Restart { service, force } => {
			// Validate input
			match service {
				Some(ref svc) => {
					if svc.is_empty() || svc.len() > 64 {
						return Err(
							"Service name must be 1-64 characters".into()
						);
					}
				},

				None => {},
			}

			println!("🔄 Restart Command");

			println!("");

			if let Some(ref svc) = service {
				println!("Restarting service: {}", svc);
			} else {
				println!("Restarting daemon...");
			}

			if force {
				println!("");

				println!("⚠️  Force mode enabled");

				println!(
					"  Note: Force restart requires proper coordination to \
					 gracefully terminate in-progress operations"
				);
			}

			let provider = ConnectDaemonProvider()
				.await
				.map_err(|e| format!("Cannot restart daemon: {}", e))?;

			match provider.Restart(service, force).await {
				Ok(Message) => {
					println!("  ✅ {}", Message);

					Ok(())
				},

				Err(e) => {
					println!("  ❌ Restart failed: {}", e);

					Err(format!("Restart failed: {}", e).into())
				},
			}
		},

		Command::Config(config_cmd) => {
			match config_cmd {
				ConfigCommand::Get { key } => {
					// Validate key
					if key.is_empty() || key.len() > 256 {
						return Err("Configuration key must be 1-256 \
						            characters"
							.into());
					}

					if key.contains('\0') || key.contains('\n') {
						return Err("Configuration key contains invalid \
						            characters"
							.into());
					}

					let provider = ConnectDaemonProvider()
						.await
						.map_err(|e| format!("Cannot get config: {}", e))?;

					println!("⚙️  Get Configuration");

					println!("  Key: {}", key);

					println!("");

					let (Section, Field, Value) = match key.split_once('.') {
						Some((Section, Field))
							if !Section.is_empty() && !Field.is_empty() =>
						{
							let Values = provider
								.GetConfiguration(Section.to_string())
								.await
								.map_err(|e| {
									format!(
										"Failed to read section '{}': {}",
										Section, e
									)
								})?;

							match Values.get(Field) {
								Some(Value) => {
									(
										Section.to_string(),
										Field.to_string(),
										Value.clone(),
									)
								},

								None => {
									return Err(format!(
										"Configuration key not found: {}",
										key
									)
									.into());
								},
							}
						},

						_ => {
							let mut Found = None;

							for &Candidate in ConfigSections {
								let Values = provider
									.GetConfiguration(Candidate.to_string())
									.await
									.map_err(|e| {
										format!(
											"Failed to read section '{}': \
											 {}",
											Candidate, e
										)
									})?;

								if let Some(Value) = Values.get(&key) {
									Found = Some((
										Candidate.to_string(),
										key.clone(),
										Value.clone(),
									));

									break;
								}
							}

							match Found {
								Some(Found) => Found,

								None => {
									return Err(format!(
										"Configuration key not found: {}",
										key
									)
									.into());
								},
							}
						},
					};

					println!("  {}.{} = {}", Section, Field, Value);

					Ok(())
				},

				ConfigCommand::Set { key, value } => {
					// Validate inputs
					if key.is_empty() || key.len() > 256 {
						return Err("Configuration key must be 1-256 \
						            characters"
							.into());
					}

					if value.len() > 8192 {
						return Err("Configuration value too long (max: 8192 \
						            characters)"
							.into());
					}

					if key.contains('\0') || key.contains('\n') {
						return Err("Configuration key contains invalid \
						            characters"
							.into());
					}

					let (Section, Field) =
						key.split_once('.').ok_or_else(|| {
							"Configuration key must use the \
							 '<section>.<key>' form, for example \
							 'updates.enabled'"
								.to_string()
						})?;

					if Section.is_empty() || Field.is_empty() {
						return Err(
							"Configuration key must name both a section \
						            and a key"
								.into(),
						);
					}

					if !ConfigSections.contains(&Section) {
						return Err(format!(
							"Unknown configuration section '{}'; valid \
							 sections: {}",
							Section,
							ConfigSections.join(", ")
						)
						.into());
					}

					let provider = ConnectDaemonProvider()
						.await
						.map_err(|e| format!("Cannot set config: {}", e))?;

					println!("⚙️  Set Configuration");

					println!("  Key: {}", key);

					println!("  Value: {}", value);

					println!("");

					let mut Updates = HashMap::new();

					Updates.insert(Field.to_string(), value.clone());

					provider
						.UpdateConfiguration(Section.to_string(), Updates)
						.await
						.map_err(|e| {
							format!("Failed to update configuration: {}", e)
						})?;

					println!("  ✅ Configuration updated: {} = {}", key, value);

					if Section == "grpc" && Field == "bind_address" {
						println!(
							"  Note: the running daemon keeps its current \
							 listener; the configured address is used on the \
							 next daemon start unless --Bind overrides it."
						);
					}

					Ok(())
				},

				ConfigCommand::Reload { validate } => {
					let manager =
						ConfigurationManager::New(DaemonConfigPathFromState())
							.map_err(|e| {
								format!(
									"Cannot create configuration manager: {}",
									e
								)
							})?;

					let ConfigPath = manager.ConfigPath().map_err(|e| {
						format!("Cannot resolve configuration path: {}", e)
					})?;

					println!("  Config file: {}", ConfigPath.display());

					if !ConfigPath.exists() {
						return Err(format!(
							"Config file not found: {}",
							ConfigPath.display()
						)
						.into());
					}

					let Config = tokio::time::timeout(
						Duration::from_secs(10),
						manager.LoadConfiguration(),
					)
					.await
					.map_err(|_| "Configuration load timed out".to_string())?
					.map_err(|e| format!("Configuration is invalid: {}", e))?;

					if validate {
						println!("  ✅ Configuration is valid");
					}

					let provider = ConnectDaemonProvider()
						.await
						.map_err(|e| format!("Cannot reload config: {}", e))?;

					for (Section, Updates) in
						ConfigurationSectionUpdates(&Config)
					{
						provider
							.UpdateConfiguration(Section.to_string(), Updates)
							.await
							.map_err(|e| {
								format!(
									"Failed to apply section '{}': {}",
									Section, e
								)
							})?;
					}

					println!(
						"  ✅ Configuration reloaded from {}",
						ConfigPath.display()
					);

					Ok(())
				},

				ConfigCommand::Show { json } => {
					let provider = ConnectDaemonProvider()
						.await
						.map_err(|e| format!("Cannot show config: {}", e))?;

					println!("⚙️  Show Configuration");

					println!("");

					let mut Sections = serde_json::Map::new();

					let mut Lines = Vec::new();

					for &Section in ConfigSections {
						let Values = provider
							.GetConfiguration(Section.to_string())
							.await
							.map_err(|e| {
								format!(
									"Failed to read section '{}': {}",
									Section, e
								)
							})?;

						let mut Object = serde_json::Map::new();

						for (Key, Value) in &Values {
							Object.insert(
								Key.clone(),
								serde_json::Value::String(Value.clone()),
							);

							Lines.push(format!(
								"{}.{} = {}",
								Section, Key, Value
							));
						}

						Sections.insert(
							Section.to_string(),
							serde_json::Value::Object(Object),
						);
					}

					if json {
						println!(
							"{}",
							serde_json::to_string_pretty(
								&serde_json::Value::Object(Sections)
							)?
						);
					} else {
						for Line in Lines {
							println!("  {}", Line);
						}
					}

					println!("");

					println!("  Default config file: {}", DefaultConfigFile);

					println!(
						"  Config directory: {}",
						dirs::config_dir()
							.map(|Each| Each.join("Air").display().to_string())
							.unwrap_or_else(|| "<config_dir>/Air".to_string())
					);

					Ok(())
				},

				ConfigCommand::Validate { path } => {
					// Validate path if provided
					match path {
						Some(ref p) => {
							if p.is_empty() || p.len() > 512 {
								return Err("Config path must be 1-512 \
								            characters"
									.into());
							}

							if p.contains("..") || p.contains('\0') {
								return Err("Config path contains invalid \
								            characters"
									.into());
							}
						},

						None => {},
					}

					println!("✅ Validate Configuration");

					println!("");

					let config_path = match path {
						Some(Path) => Path,

						None => {
							let Manager = ConfigurationManager::New(
								DaemonConfigPathFromState(),
							)
							.map_err(|e| {
								format!(
									"Cannot create configuration \
										 manager: {}",
									e
								)
							})?;

							Manager
								.ConfigPath()
								.map_err(|e| {
									format!(
										"Cannot resolve configuration \
										 path: {}",
										e
									)
								})?
								.display()
								.to_string()
						},
					};

					println!("  Config file: {}", config_path);

					println!("");

					if !std::path::Path::new(&config_path).exists() {
						println!("  ❌ Config file not found");

						println!(
							"  Hint: Create a config file or use defaults"
						);

						return Err(format!(
							"Config file not found: {}",
							config_path
						)
						.into());
					}

					println!("  ✅ Config file exists");

					println!("  Running schema and value validation...");

					println!(
						"  ✅ Configuration is valid (profile: {})",
						(match tokio::time::timeout(
							Duration::from_secs(10),
							ConfigurationManager::New(Some(
								config_path.clone()
							))
							.map_err(|e| {
								format!(
									"Cannot create configuration \
									 manager: {}",
									e
								)
							})?
							.LoadConfiguration(),
						)
						.await
						{
							Ok(Ok(config)) => config,

							Ok(Err(e)) => {
								println!(
									"  ❌ Configuration is invalid: {}",
									e
								);

								return Err(format!(
									"Configuration validation failed: {}",
									e
								)
								.into());
							},

							Err(_) => {
								println!(
									"  ❌ Configuration validation timed out"
								);

								return Err(
									"Configuration validation timed out".into(),
								);
							},
						})
						.Profile
					);

					Ok(())
				},
			}
		},

		Command::Metrics { json, service } => {
			// Validate inputs
			match service {
				Some(ref svc) => {
					if svc.is_empty() || svc.len() > 64 {
						return Err(
							"Service name must be 1-64 characters".into()
						);
					}
				},

				None => {},
			}

			let provider = match ConnectDaemonProvider().await {
				Ok(provider) => provider,

				Err(e) => {
					println!("📊 Metrics");

					println!("");

					println!("  Status: ❌ Cannot connect to daemon");

					println!("  Error: {}", e);

					return Err(
						format!("Cannot retrieve metrics: {}", e).into()
					);
				},
			};

			let metrics = provider.GetStatus().await.map_err(|e| {
				format!("Failed to retrieve daemon metrics: {}", e)
			})?;

			if json {
				println!(
					"{}",
					serde_json::to_string_pretty(&serde_json::json!({
						"active_requests": metrics.active_requests,
						"average_response_time": metrics.average_response_time,
						"cpu_usage_percent": metrics.cpu_usage_percent,
						"failed_requests": metrics.failed_requests,
						"memory_usage_mb": metrics.memory_usage_mb,
						"service": service,
						"successful_requests": metrics.successful_requests,
						"total_requests": metrics.total_requests,
						"uptime_seconds": metrics.uptime_seconds,
						"version": metrics.version,
					}))?
				);
			} else {
				println!("📊 Metrics");

				println!("");

				println!("  Status: ✅ Daemon is running");

				println!("  Version: {}", metrics.version);

				println!("  Uptime: {}s", metrics.uptime_seconds);

				println!("  Total requests: {}", metrics.total_requests);

				println!(
					"  Successful requests: {}",
					metrics.successful_requests
				);

				println!("  Failed requests: {}", metrics.failed_requests);

				println!("  Active requests: {}", metrics.active_requests);

				println!(
					"  Average response time: {:.2} ms",
					metrics.average_response_time
				);

				println!("  Memory usage: {:.2} MB", metrics.memory_usage_mb);

				println!("  CPU usage: {:.2} %", metrics.cpu_usage_percent);

				if let Some(ref svc) = service {
					println!("");

					println!(
						"  Note: the daemon reports global metrics only; \
						 service-specific metrics for '{}' are not \
						 exposed over gRPC",
						svc
					);
				}
			}

			Ok(())
		},

		Command::Logs { service, tail, filter, follow } => {
			// Validate inputs
			match service {
				Some(ref svc) => {
					if svc.is_empty() || svc.len() > 64 {
						return Err(
							"Service name must be 1-64 characters".into()
						);
					}
				},

				None => {},
			}

			match tail {
				Some(n) => {
					if n < 1 || n > 10000 {
						return Err("Tail count must be 1-10000 lines".into());
					}
				},

				None => {},
			}

			match filter {
				Some(ref f) => {
					if f.is_empty() || f.len() > 512 {
						return Err(
							"Filter string must be 1-512 characters".into()
						);
					}
				},

				None => {},
			}

			println!("📝 Logs");

			println!("");

			let log_file = match ResolveLogFile().await {
				Some(File) => File,
				None => {
					println!("  Log file: Not configured");
					println!(
						"  Set via: Logging.FilePath, AIR_LOG_FILE=/path/to/Air.log or AIR_LOG_DIR=/path/to/logs"
					);
					println!(
						"  Logs are likely going to stdout/stderr; use journalctl (Linux/macOS) or Event Viewer (Windows)"
					);
					return Err("No log file configured".into());
				},
			};

			println!("  Log file: {}", log_file.display());

			if !log_file.exists() {
				println!("  Status: ❌ Log file not found");
				return Err(format!(
					"Log file not found: {}",
					log_file.display()
				)
				.into());
			}

			println!("  Status: ✅ Log file exists");

			println!("");

			let TailCount = tail.unwrap_or(100);

			PrintLogTail(
				&log_file,
				TailCount,
				filter.as_deref(),
				service.as_deref(),
			)
			.await?;

			if follow {
				println!("");
				println!(
					"Following {} (press Ctrl+C to stop)...",
					log_file.display()
				);
				FollowLogFile(&log_file, filter.as_deref(), service.as_deref())
					.await?;
			}

			Ok(())
		},

		Command::Debug(debug_cmd) => {
			match debug_cmd {
				DebugCommand::DumpState { service, json } => {
					// Validate input
					match service {
						Some(ref svc) => {
							if svc.is_empty() || svc.len() > 64 {
								return Err("Service name must be 1-64 \
								            characters"
									.into());
							}
						},

						None => {},
					}

					println!("🔧 Debug: Dump State");

					println!("");

					let manager =
						ConfigurationManager::New(DaemonConfigPathFromState())
							.map_err(|e| {
								format!(
									"Cannot create configuration \
									 manager: {}",
									e
								)
							})?;

					let configuration = match tokio::time::timeout(
						Duration::from_secs(10),
						manager.LoadConfiguration(),
					)
					.await
					{
						Ok(Ok(config)) => Arc::new(config),

						Ok(Err(e)) => {
							return Err(format!(
								"Failed to load configuration: {}",
								e
							)
							.into());
						},

						Err(_) => {
							return Err("Configuration load timed out".into());
						},
					};

					let state = match tokio::time::timeout(
						Duration::from_secs(10),
						AppState::New(configuration.clone()),
					)
					.await
					{
						Ok(Ok(state)) => state,

						Ok(Err(e)) => {
							return Err(format!(
								"Failed to initialise application \
								 state: {}",
								e
							)
							.into());
						},

						Err(_) => {
							return Err(
								"Application state initialisation timed out"
									.into(),
							);
						},
					};

					let ServiceStatuses = state.GetAllServiceStatuses().await;

					if let Some(ref svc) = service {
						if !ServiceStatuses.contains_key(svc) {
							println!("  ❌ Unknown service: {}", svc);

							return Err(
								format!("Unknown service: {}", svc).into()
							);
						}
					}

					let Metrics = state.GetMetrics().await;

					let Resources = state.GetResourceUsage().await;

					let ActiveRequests = state.GetActiveRequestCount().await;

					let Connections = state.GetConnectionHealthReport().await;

					let ConfigurationJSON =
						ConfigurationManager::ExportToJSON(&configuration)
							.map_err(|e| {
								format!("Failed to export configuration: {}", e)
							})?;

					let ConfigurationValue =
						serde_json::from_str::<serde_json::Value>(
							&ConfigurationJSON,
						)
						.map_err(|e| {
							format!(
								"Failed to parse exported \
								 configuration: {}",
								e
							)
						})?;

					let ServiceMap:serde_json::Map<String, serde_json::Value> =
						match service {
							Some(ref svc) => {
								let mut map = serde_json::Map::new();

								if let Some(status) = ServiceStatuses.get(svc) {
									map.insert(
										svc.clone(),
										serde_json::json!(status),
									);
								}

								map
							},

							None => {
								ServiceStatuses
									.iter()
									.map(|(name, status)| {
										(
											name.clone(),
											serde_json::json!(status),
										)
									})
									.collect()
							},
						};

					if json {
						println!(
							"{}",
							serde_json::to_string_pretty(&serde_json::json!({
								"activeRequests": ActiveRequests,
								"configuration": ConfigurationValue,
								"connections": Connections,
								"metrics": Metrics,
								"resources": Resources,
								"services": ServiceMap,
							}))?
						);
					} else {
						if let Some(ref svc) = service {
							println!("  Service: {}", svc);
						}

						println!("  Services:");

						for (name, status) in &ServiceStatuses {
							if service
								.as_deref()
								.map(|selected| selected == name.as_str())
								.unwrap_or(true)
							{
								println!("    {}: {:?}", name, status);
							}
						}

						println!(
							"  Configuration profile: {}",
							configuration.Profile
						);

						println!(
							"  Metrics: total={} successful={} failed={} \
							 avg_response={:.2}ms uptime={}s",
							Metrics.TotalRequest,
							Metrics.SuccessfulRequest,
							Metrics.FailedRequest,
							Metrics.AverageResponseTime,
							Metrics.UptimeSeconds
						);

						println!(
							"  Resources: memory={:.2}MB cpu={:.2}% \
							 disk={:.2}MB",
							Resources.MemoryUsageMb,
							Resources.CPUUsagePercent,
							Resources.DiskUsageMb
						);

						println!("  Active requests: {}", ActiveRequests);

						println!(
							"  Connections: total={} healthy={} stale={}",
							Connections.TotalConnection,
							Connections.HealthyConnection,
							Connections.StaleConnection
						);
					}

					Ok(())
				},

				DebugCommand::DumpConnections { format } => {
					println!("🔧 Debug: Dump Connections");

					println!("");

					let OutputJSON = match format.as_deref() {
						Some(fmt) if fmt.eq_ignore_ascii_case("json") => true,

						Some(fmt) if fmt.eq_ignore_ascii_case("text") => false,

						Some(fmt) => {
							return Err(format!(
								"Unsupported format '{}': expected \
								 'json' or 'text'",
								fmt
							)
							.into());
						},

						None => false,
					};

					let manager =
						ConfigurationManager::New(DaemonConfigPathFromState())
							.map_err(|e| {
								format!(
									"Cannot create configuration \
									 manager: {}",
									e
								)
							})?;

					let configuration = match tokio::time::timeout(
						Duration::from_secs(10),
						manager.LoadConfiguration(),
					)
					.await
					{
						Ok(Ok(config)) => Arc::new(config),

						Ok(Err(e)) => {
							return Err(format!(
								"Failed to load configuration: {}",
								e
							)
							.into());
						},

						Err(_) => {
							return Err("Configuration load timed out".into());
						},
					};

					let state = match tokio::time::timeout(
						Duration::from_secs(10),
						AppState::New(configuration.clone()),
					)
					.await
					{
						Ok(Ok(state)) => state,

						Ok(Err(e)) => {
							return Err(format!(
								"Failed to initialise application \
								 state: {}",
								e
							)
							.into());
						},

						Err(_) => {
							return Err(
								"Application state initialisation timed \
								 out"
								.into(),
							);
						},
					};

					let Report = state.GetConnectionHealthReport().await;

					let mut Connections = Vec::new();

					for Kind in [
						ConnectionType::MountainMain,
						ConnectionType::MountainWorker,
						ConnectionType::Cocoon,
						ConnectionType::Wind,
						ConnectionType::External,
					] {
						Connections
							.extend(state.GetConnectionsByType(Kind).await);
					}

					if OutputJSON {
						println!(
							"{}",
							serde_json::to_string_pretty(&serde_json::json!({
								"connections": Connections,
								"report": Report,
								"total": Connections.len(),
							}))?
						);
					} else {
						println!("  Connections: {}", Connections.len());

						for Connection in &Connections {
							println!(
								"    {}: type={:?} active={} \
								 client={} v{} lastHeartbeat={}",
								Connection.ConnectionID,
								Connection.ConnectionType,
								Connection.IsActive,
								Connection.ClientID,
								Connection.ClientVersion,
								Connection.LastHeartbeat
							);
						}

						println!(
							"  Report: total={} healthy={} stale={} \
							 lastChecked={}",
							Report.TotalConnection,
							Report.HealthyConnection,
							Report.StaleConnection,
							Report.LastChecked
						);
					}

					Ok(())
				},

				DebugCommand::HealthCheck { verbose, service } => {
					// Validate input
					match service {
						Some(ref svc) => {
							if svc.is_empty() || svc.len() > 64 {
								return Err("Service name must be 1-64 \
							            characters"
									.into());
							}
						},

						None => {},
					}

					println!("🔧 Debug: Health Check");

					println!("");

					let provider = match ConnectDaemonProvider().await {
						Ok(provider) => provider,

						Err(e) => {
							println!("  Overall: ❌ Daemon unreachable");

							println!("  Error: {}", e);

							return Err(
								format!("Health check failed: {}", e).into()
							);
						},
					};

					let healthy =
						provider.Client().HealthCheck().await.map_err(|e| {
							format!("Health check RPC failed: {}", e)
						})?;

					let status = provider.GetStatus().await.map_err(|e| {
						format!("Failed to retrieve daemon status: {}", e)
					})?;

					let resources =
						provider.GetResourceUsage().await.map_err(|e| {
							format!("Failed to retrieve resource usage: {}", e)
						})?;

					let mut Services = Vec::new();

					for (Name, Section) in [
						("Authentication", "authentication"),
						("Updates", "updates"),
						("Download Manager", "downloader"),
						("File Indexer", "indexing"),
					] {
						let Values = provider
							.GetConfiguration(Section.to_string())
							.await
							.map_err(|e| {
								format!(
									"Failed to read '{}' configuration: {}",
									Section, e
								)
							})?;

						let Enabled = Values
							.get("enabled")
							.map(|Value| Value.as_str() == "true")
							.unwrap_or(false);

						Services.push((Name, Section, Enabled));
					}

					println!(
						"  Overall: {}",
						if healthy { "✅ Healthy" } else { "❌ Unhealthy" }
					);

					println!("  Version: {}", status.version);

					println!("  Uptime: {}s", status.uptime_seconds);

					println!("");

					if let Some(svc) = service {
						if svc.eq_ignore_ascii_case("grpc")
							|| svc.eq_ignore_ascii_case("grpc server")
						{
							println!("  Service: {}", svc);

							println!(
								"  gRPC Server: {}",
								if healthy {
									"✅ Responding"
								} else {
									"❌ Unhealthy"
								}
							);
						} else {
							let entry =
								Services.iter().find(|(Name, Section, _)| {
									Name.eq_ignore_ascii_case(svc.as_str())
										|| Section
											.eq_ignore_ascii_case(svc.as_str())
								});

							match entry {
								Some(Entry) => {
									let (Name, Section, Enabled) = *Entry;

									println!("  Service: {}", svc);

									println!("  Configured name: {}", Name);

									println!(
										"  Configuration section: {}",
										Section
									);

									println!(
										"  Enabled: {}",
										if Enabled {
											"✅ Yes"
										} else {
											"⏸️  No"
										}
									);
								},

								None => {
									return Err(format!(
										"Unknown service: {}",
										svc
									)
									.into());
								},
							}
						}
					} else {
						println!("  Services:");

						println!(
							"    gRPC Server: {}",
							if healthy {
								"✅ Responding"
							} else {
								"❌ Unhealthy"
							}
						);

						for &(Name, _, Enabled) in &Services {
							println!(
								"    {}: {}",
								Name,
								if Enabled {
									"✅ Enabled"
								} else {
									"⏸️  Disabled"
								}
							);
						}
					}

					if verbose {
						println!("");

						println!("  🔍 Verbose Information:");

						println!("    Address: {}", provider.Address());

						println!(
							"    Memory usage: {:.2} MB",
							resources.memory_usage_mb
						);

						println!(
							"    CPU usage: {:.2} %",
							resources.cpu_usage_percent
						);

						println!(
							"    Disk usage: {:.2} MB",
							resources.disk_usage_mb
						);

						println!(
							"    Network usage: {:.2} Mbps",
							resources.network_usage_mbps
						);

						println!(
							"    Active requests: {}",
							status.active_requests
						);

						println!(
							"    Average response time: {:.2} ms",
							status.average_response_time
						);
					}

					Ok(())
				},

				DebugCommand::Diagnostics { level } => {
					println!("🔧 Debug: Diagnostics");

					println!("");

					println!("  Level: {:?}", level);

					println!("");

					// Show system information
					println!("  System Information:");

					println!("    OS: {}", std::env::consts::OS);

					println!("    Arch: {}", std::env::consts::ARCH);

					println!("    Air Version: {}", Version);

					println!("");

					match AttemptDaemonConnection().await {
						Ok(_) => {
							println!("  Daemon: ✅ Running");
						},

						Err(e) => {
							println!("  Daemon: ❌ Running");

							println!("  Error: {}", e);
						},
					}

					println!("");

					println!(
						"  Note: Advanced diagnostics require additional \
						 infrastructure:"
					);

					println!("    - Thread dump");

					println!("    - Memory profiling");

					println!("    - Lock contention analysis");

					println!("    - Resource leak detection");

					println!("    - Performance bottlenecks");

					Ok(())
				},
			}
		},
	}
}

const ConfigSections:&[&str] = &[
	"grpc",
	"authentication",
	"updates",
	"downloader",
	"indexing",
	"logging",
	"performance",
];

/// Build one key/value update map per configuration section from `Config`.
fn ConfigurationSectionUpdates(
	Config:&Struct,
) -> Vec<(&'static str, HashMap<String, String>)> {
	let mut Sections = Vec::new();

	let mut gRPC = HashMap::new();

	gRPC.insert("bind_address".to_string(), Config.gRPC.BindAddress.clone());

	gRPC.insert(
		"max_connections".to_string(),
		Config.gRPC.MaxConnections.to_string(),
	);

	gRPC.insert(
		"request_timeout_secs".to_string(),
		Config.gRPC.RequestTimeoutSecs.to_string(),
	);

	Sections.push(("grpc", gRPC));

	let mut Authentication = HashMap::new();

	Authentication.insert(
		"enabled".to_string(),
		Config.Authentication.Enabled.to_string(),
	);

	Authentication.insert(
		"credentials_path".to_string(),
		Config.Authentication.CredentialsPath.clone(),
	);

	Authentication.insert(
		"token_expiration_hours".to_string(),
		Config.Authentication.TokenExpirationHours.to_string(),
	);

	Authentication.insert(
		"max_sessions".to_string(),
		Config.Authentication.MaxSessions.to_string(),
	);

	Sections.push(("authentication", Authentication));

	let mut Updates = HashMap::new();

	Updates.insert("enabled".to_string(), Config.Updates.Enabled.to_string());

	Updates.insert(
		"check_interval_hours".to_string(),
		Config.Updates.CheckIntervalHours.to_string(),
	);

	Updates.insert(
		"update_server_url".to_string(),
		Config.Updates.UpdateServerURL.clone(),
	);

	Updates.insert(
		"auto_download".to_string(),
		Config.Updates.AutoDownload.to_string(),
	);

	Updates.insert(
		"auto_install".to_string(),
		Config.Updates.AutoInstall.to_string(),
	);

	Updates.insert("channel".to_string(), Config.Updates.Channel.clone());

	Sections.push(("updates", Updates));

	let mut Downloader = HashMap::new();

	Downloader
		.insert("enabled".to_string(), Config.Downloader.Enabled.to_string());

	Downloader.insert(
		"max_concurrent_downloads".to_string(),
		Config.Downloader.MaxConcurrentDownloads.to_string(),
	);

	Downloader.insert(
		"download_timeout_secs".to_string(),
		Config.Downloader.DownloadTimeoutSecs.to_string(),
	);

	Downloader.insert(
		"max_retries".to_string(),
		Config.Downloader.MaxRetries.to_string(),
	);

	Downloader.insert(
		"cache_directory".to_string(),
		Config.Downloader.CacheDirectory.clone(),
	);

	Sections.push(("downloader", Downloader));

	let mut Indexing = HashMap::new();

	Indexing.insert("enabled".to_string(), Config.Indexing.Enabled.to_string());

	Indexing.insert(
		"max_file_size_mb".to_string(),
		Config.Indexing.MaxFileSizeMb.to_string(),
	);

	Indexing
		.insert("file_types".to_string(), Config.Indexing.FileTypes.join(","));

	Indexing.insert(
		"update_interval_minutes".to_string(),
		Config.Indexing.UpdateIntervalMinutes.to_string(),
	);

	Indexing.insert(
		"index_directory".to_string(),
		Config.Indexing.IndexDirectory.clone(),
	);

	Indexing.insert(
		"max_parallel_indexing".to_string(),
		Config.Indexing.MaxParallelIndexing.to_string(),
	);

	Sections.push(("indexing", Indexing));

	let mut Logging = HashMap::new();

	Logging.insert("level".to_string(), Config.Logging.Level.clone());

	Logging.insert(
		"file_path".to_string(),
		Config.Logging.FilePath.clone().unwrap_or_default(),
	);

	Logging.insert(
		"console_enabled".to_string(),
		Config.Logging.ConsoleEnabled.to_string(),
	);

	Logging.insert(
		"max_file_size_mb".to_string(),
		Config.Logging.MaxFileSizeMb.to_string(),
	);

	Logging
		.insert("max_files".to_string(), Config.Logging.MaxFiles.to_string());

	Sections.push(("logging", Logging));

	let mut Performance = HashMap::new();

	Performance.insert(
		"memory_limit_mb".to_string(),
		Config.Performance.MemoryLimitMb.to_string(),
	);

	Performance.insert(
		"cpu_limit_percent".to_string(),
		Config.Performance.CPULimitPercent.to_string(),
	);

	Performance.insert(
		"disk_limit_mb".to_string(),
		Config.Performance.DiskLimitMb.to_string(),
	);

	Performance.insert(
		"background_task_interval_secs".to_string(),
		Config.Performance.BackgroundTaskIntervalSecs.to_string(),
	);

	Sections.push(("performance", Performance));

	Sections
}

/// Resolve the log file from `AIR_LOG_FILE`, the newest log file in
/// `AIR_LOG_DIR`, or the configured `Logging.FilePath`, falling back to the
/// newest daily `<prefix>.<date>` file beside a configured prefix. The
/// configuration is loaded from the path recorded in the daemon state file
/// when available, else the default path.
async fn ResolveLogFile() -> Option<PathBuf> {
	if let Ok(File) = env::var("AIR_LOG_FILE") {
		if !File.is_empty() {
			let FilePath = PathBuf::from(File);

			if FilePath.exists() {
				return Some(FilePath);
			}

			// The daily appender writes `<file name>.<date>` beside the
			// configured prefix, so look for the newest matching file.
			if let Some(Newest) = NewestLogFileForPrefix(&FilePath) {
				return Some(Newest);
			}

			return Some(FilePath);
		}
	}

	if let Ok(Directory) = env::var("AIR_LOG_DIR") {
		if !Directory.is_empty() {
			if let Some(Newest) = NewestLogFile(Path::new(&Directory), None) {
				return Some(Newest);
			}
		}
	}

	if let Ok(Manager) = ConfigurationManager::New(DaemonConfigPathFromState())
	{
		if let Ok(Config) = Manager.LoadConfiguration().await {
			if let Some(FilePath) = Config.Logging.FilePath {
				if !FilePath.is_empty() {
					if let Ok(Expanded) =
						ConfigurationManager::Struct::ExpandPath(&FilePath)
					{
						if Expanded.exists() {
							return Some(Expanded);
						}

						if let Some(Newest) = NewestLogFileForPrefix(&Expanded)
						{
							return Some(Newest);
						}

						return Some(Expanded);
					}
				}
			}
		}
	}

	None
}

/// Return the newest daily log file beside `FilePath` whose name starts with
/// its file name.
fn NewestLogFileForPrefix(FilePath:&Path) -> Option<PathBuf> {
	let Directory = FilePath.parent()?;

	let Prefix = FilePath.file_name()?.to_string_lossy().to_string();

	NewestLogFile(Directory, Some(&Prefix))
}

/// Return the most recently modified log file in `Directory`.
///
/// When `Prefix` is `Some`, only files whose name starts with it are
/// considered; otherwise only files whose name contains `.log` are.
fn NewestLogFile(Directory:&Path, Prefix:Option<&str>) -> Option<PathBuf> {
	let Entries = std::fs::read_dir(Directory).ok()?;

	let mut Newest:Option<(std::time::SystemTime, PathBuf)> = None;

	for Entry in Entries.flatten() {
		let FilePath = Entry.path();

		if !FilePath.is_file() {
			continue;
		}

		let Name = FilePath
			.file_name()
			.and_then(|Name| Name.to_str())
			.unwrap_or("")
			.to_string();

		let IsLog = match Prefix {
			Some(Prefix) => Name.starts_with(Prefix),

			None => {
				let Lower = Name.to_ascii_lowercase();

				Lower.contains(".log") && !Lower.ends_with(".gz")
			},
		};

		if !IsLog {
			continue;
		}

		let Modified = Entry
			.metadata()
			.ok()
			.and_then(|Metadata| Metadata.modified().ok())
			.unwrap_or(std::time::UNIX_EPOCH);

		if Newest.as_ref().map(|(Time, _)| Modified > *Time).unwrap_or(true) {
			Newest = Some((Modified, FilePath));
		}
	}

	Newest.map(|(_, FilePath)| FilePath)
}

/// Whether a log line passes the optional filter and service substrings.
fn LogLineMatches(
	Line:&str,

	PatternFilter:Option<&str>,

	ServiceFilter:Option<&str>,
) -> bool {
	let Lower = Line.to_ascii_lowercase();

	if let Some(Pattern) = PatternFilter {
		if !Lower.contains(Pattern.to_ascii_lowercase().as_str()) {
			return false;
		}
	}

	if let Some(Service) = ServiceFilter {
		if !Lower.contains(Service.to_ascii_lowercase().as_str()) {
			return false;
		}
	}

	true
}

/// Print the last `MaxLines` lines of `FilePath` that match the filters.
async fn PrintLogTail(
	FilePath:&Path,

	MaxLines:usize,

	PatternFilter:Option<&str>,

	ServiceFilter:Option<&str>,
) -> Result<(), Box<dyn std::error::Error>> {
	let Content = tokio::fs::read_to_string(FilePath).await.map_err(|e| {
		format!("Failed to read log file '{}': {}", FilePath.display(), e)
	})?;

	let Lines:Vec<&str> = Content.lines().collect();

	let Start = Lines.len().saturating_sub(MaxLines);

	for Line in &Lines[Start..] {
		if LogLineMatches(Line, PatternFilter, ServiceFilter) {
			println!("{}", Line);
		}
	}

	Ok(())
}

/// Follow a log file, printing newly appended matching lines until Ctrl+C.
async fn FollowLogFile(
	FilePath:&Path,

	PatternFilter:Option<&str>,

	ServiceFilter:Option<&str>,
) -> Result<(), Box<dyn std::error::Error>> {
	use tokio::io::{AsyncReadExt, AsyncSeekExt};

	let mut Offset = tokio::fs::metadata(FilePath)
		.await
		.map(|Metadata| Metadata.len())
		.unwrap_or(0);

	let mut CtrlC = Box::pin(signal::ctrl_c());

	loop {
		tokio::select! {
			_ = &mut CtrlC => {
				break;
			}

			_ = tokio::time::sleep(Duration::from_millis(500)) => {
				let Length = tokio::fs::metadata(FilePath)
					.await
					.map(|Metadata| Metadata.len())
					.unwrap_or(0);

				if Length < Offset {
					Offset = 0;
				}

				if Length > Offset {
					// Reopen on every read so a rotation that renamed the
					// previous file is followed without reading stale bytes.
					let mut File = match tokio::fs::File::open(FilePath).await
					{
						Ok(File) => File,

						// The file was rotated away between metadata and open;
						// wait for the next write to recreate it.
						Err(_) => continue,
					};

					File.seek(std::io::SeekFrom::Start(Offset))
						.await
						.map_err(|e| format!("Failed to seek log file: {}", e))?;

					let mut Buffer = Vec::new();

					File.read_to_end(&mut Buffer).await.map_err(|e| {
						format!("Failed to read log file: {}", e)
					})?;

					Offset += Buffer.len() as u64;

					for Line in String::from_utf8_lossy(&Buffer).lines() {
						if LogLineMatches(Line, PatternFilter, ServiceFilter) {
							println!("{}", Line);
						}
					}
				}
			}
		}
	}

	Ok(())
}

/// Resolve a `host:port` or `[IPv6]:port` bind address to a socket address.
fn ResolveBindAddress(Address:&str) -> Result<SocketAddr, String> {
	if let Ok(Parsed) = Address.parse::<SocketAddr>() {
		return Ok(Parsed);
	}

	use std::net::ToSocketAddrs;

	let mut Addresses = Address
		.to_socket_addrs()
		.map_err(|e| format!("Invalid bind address '{}': {}", Address, e))?;

	Addresses.next().ok_or_else(|| {
		format!("Bind address '{}' resolved to no socket address", Address)
	})
}

/// Validate command parameters before execution.
///
/// Only checks the optional `Status` service name length (max 64 characters);
/// every other command passes unchanged.
///
/// # Errors
///
/// Returns an error string when the `Status` service name is empty or longer
/// than 64 characters.
///
/// # FUTURE Enhancements
/// - Add timeout parameter validation
/// - Add rate limit checks for commands
/// - Implement command permission checks
fn ValidateCommand(cmd:&Command) -> Result<(), String> {
	match cmd {
		Command::Status { service, .. } => {
			if let Some(Service) = service.as_ref() {
				if Service.is_empty() || Service.len() > 64 {
					return Err(
						"Service name must be 1-64 characters".to_string()
					);
				}
			}
		},

		_ => {},
	}

	Ok(())
}

/// Connect to the running daemon's Vine gRPC endpoint through the Air
/// client facade, with a 5 s connection timeout. The address comes from
/// `ResolveDaemonAddress` so a daemon started with `--Bind` or a configured
/// `gRPC.BindAddress` is reachable.
///
/// # Errors
///
/// Returns an error string when the address cannot be parsed, the connection
/// fails or the attempt exceeds 5 seconds.
async fn ConnectDaemonProvider() -> Result<AirServiceProvider, String> {
	let BindAddress = ResolveDaemonAddress().await;

	let address = format!("http://{}", BindAddress);

	match tokio::time::timeout(
		Duration::from_secs(5),
		AirServiceProvider::new(address),
	)
	.await
	{
		Ok(Ok(provider)) => Ok(provider),

		Ok(Err(e)) => Err(e.to_string()),

		Err(_) => {
			Err(format!("Timed out connecting to daemon at {}", BindAddress))
		},
	}
}

/// Attempt to connect to the running daemon with retry logic.
///
/// Creates a TCP connection to the address resolved by
/// `ResolveDaemonAddress` with a 5 s timeout per attempt, retrying up to
/// `max_retries` times with exponential backoff starting at
/// `initial_delay_ms`.
///
/// # Errors
///
/// Returns an error string after `max_retries + 1` failed or timed-out
/// attempts.
async fn AttemptDaemonConnectionWithRetry(
	max_retries:usize,

	initial_delay_ms:u64,
) -> Result<(), String> {
	use tokio::{
		net::TcpStream,
		time::{Duration, timeout},
	};

	let mut attempt = 0;

	let mut delay_ms = initial_delay_ms;

	let BindAddress = ResolveDaemonAddress().await;

	loop {
		attempt += 1;

		dev_log!(
			"lifecycle",
			"[DaemonConnection] Attempt {} of {}",
			attempt,
			max_retries + 1
		);

		// Timeout: 5 seconds per attempt
		let connection_result = timeout(Duration::from_secs(5), async {
			TcpStream::connect(BindAddress.as_str()).await
		})
		.await;

		match connection_result {
			Ok(Ok(_stream)) => {
				dev_log!(
					"lifecycle",
					"[DaemonConnection] Connected successfully on attempt {}",
					attempt
				);

				return Ok(());
			},

			Ok(Err(e)) => {
				dev_log!(
					"lifecycle",
					"[DaemonConnection] Attempt {} failed: {}",
					attempt,
					e
				);
			},

			Err(_) => {
				dev_log!(
					"lifecycle",
					"[DaemonConnection] Attempt {} timed out",
					attempt
				);
			},
		}

		// Check if we've exhausted retries
		if attempt > max_retries {
			break;
		}

		// Exponential backoff: wait before next retry
		dev_log!(
			"lifecycle",
			"[DaemonConnection] Waiting {}ms before retry...",
			delay_ms
		);

		tokio::time::sleep(Duration::from_millis(delay_ms)).await;

		delay_ms = delay_ms * 2; // Double the delay for next attempt
	}

	Err(format!("Failed to connect after {} attempts", max_retries + 1))
}

/// Attempt to connect to the running daemon with 3 retries and a 500 ms
/// initial delay.
async fn AttemptDaemonConnection() -> Result<(), String> {
	// Default: 3 retries with 500ms initial delay
	AttemptDaemonConnectionWithRetry(3, 500).await
}

/// Export the collector's metrics in Prometheus text format.
///
/// Wraps `ExportMetrics` in `catch_unwind` and returns a `# ERROR:` line when
/// export fails, panics or exceeds 10 MB. Not wired to an HTTP endpoint.
///
/// # FUTURE Enhancements
/// - Add timeout for metrics export (should not block daemon)
/// - Implement metric label support (service, host, etc.)
/// - Add counter reset capability
/// - Implement metric filtering via query parameters
/// - Add histogram quantiles (p50, p95, p99)
/// - Support both Prometheus and OpenMetrics formats
fn HandleMetricsRequest() -> String {
	// Defensive: Use a timeout to prevent metrics export from blocking
	let _timeout_duration = std::time::Duration::from_millis(100);

	let metrics_collector = Metrics::GetMetrics::Fn();

	// Export metrics with error handling and timeout
	let export_result =
		std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
			metrics_collector.ExportMetrics()
		}));

	match export_result {
		Ok(Ok(metrics_text)) => {
			// Validate metrics text is not too large
			if metrics_text.len() > 10_000_000 {
				dev_log!(
					"metrics",
					"error: [Metrics] Exported metrics unreasonably large \
					 (size: {} bytes)",
					metrics_text.len()
				);

				format!("# ERROR: Metrics export too large (max: 10MB)\n")
			} else {
				metrics_text
			}
		},

		Ok(Err(e)) => {
			dev_log!(
				"metrics",
				"error: [Metrics] Failed to export metrics: {}",
				e
			);

			format!("# ERROR: Failed to export metrics: {}\n", e)
		},

		Err(_) => {
			dev_log!("metrics", "error: [Metrics] Metrics export panicked");

			format!("# ERROR: Metrics export failed due to internal error\n")
		},
	}
}

// =============================================================================
// Daemon Application Entry Point
// =============================================================================

/// Run the Air daemon.
///
/// Initialises telemetry, parses arguments (CLI commands initialise
/// environment-only logging, run and exit the process), validates the
/// environment and observability, loads and validates configuration under a
/// 10 s timeout, initialises logging from the configuration, acquires the
/// daemon lock, initialises health, application state, hot reload and the core
/// services, registers health checks, starts the Vine gRPC server on `--Bind`,
/// the configured `gRPC.BindAddress` or `DefaultBindAddress`, spawns
/// connection and health monitors, writes the daemon state file, then waits
/// for SIGINT/SIGTERM or a restart request and shuts down (relaunching the
/// same executable with the same arguments after a restart request).
///
/// # Errors
///
/// Returns an error when environment validation, configuration loading or
/// validation, lock acquisition, state or service initialisation, bind
/// address parsing, route-policy refusal, gRPC bind failure, or early gRPC
/// server startup fails. The daemon lock is released before returning on
/// application-state initialisation failure and on a gRPC bind failure.
///
/// # FUTURE Enhancements
/// - Implement configuration hot-reload signal handling (SIGHUP)
/// - Add startup timeout and failure recovery
/// - Implement daemon mode forking (Unix)
/// - Add Windows service integration
/// - Implement crash recovery and restart
/// - Add pre-flight environment checks
/// - Implement feature flag system
async fn RunDaemon() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
	// -------------------------------------------------------------------------
	// [Boot] [Telemetry] Bring up shared OTLP telemetry so any
	// boot error captured from this point lands in the project. No-op in
	// release builds and when `Capture=false`. Idempotent.
	// -------------------------------------------------------------------------
	Common::Telemetry::Initialize::Fn(Common::Telemetry::Tier::Enum::Air).await;

	// -------------------------------------------------------------------------
	// [Boot] [Args] Parse command line arguments before logging setup so a
	// daemon start can apply the configured `Logging.*` settings. CLI commands
	// keep the environment-only logging setup.
	// -------------------------------------------------------------------------
	Trace!("[Boot] [Args] Parsing command line arguments...");

	let Parsed = CliRoot::parse();

	let (config_path, bind_address) = match RunCli(Parsed.Verb) {
		Ok(CliOutcome::Command(cmd)) => {
			InitializeLogging();

			dev_log!("lifecycle", "[Boot] CLI command detected, executing...");

			match HandleCommand(cmd).await {
				Ok(()) => {
					dev_log!(
						"lifecycle",
						"[Boot] CLI command completed successfully"
					);

					Logging::ContextLogger::ShutdownLogger();

					std::process::exit(0);
				},

				Err(e) => {
					eprintln!("Error: {}", e);

					Logging::ContextLogger::ShutdownLogger();

					std::process::exit(1);
				},
			}
		},

		Ok(CliOutcome::Daemon { Config, Bind }) => (Config, Bind),

		Err(Cause) => {
			InitializeLogging();

			eprintln!("Error: {}", Cause);

			Logging::ContextLogger::ShutdownLogger();

			std::process::exit(1);
		},
	};

	dev_log!("lifecycle", "[Boot] ===========================================");

	dev_log!("lifecycle", "[Boot] Starting Air Daemon");

	dev_log!("lifecycle", "[Boot] ===========================================");

	dev_log!(
		"lifecycle",
		"[Boot] Version: {} ({})",
		env!("CARGO_PKG_VERSION"),
		env!("CARGO_PKG_NAME")
	);

	dev_log!(
		"lifecycle",
		"[Boot] Build: {}",
		env::var("BUILD_TIMESTAMP").unwrap_or_else(|_| "unknown".to_string())
	);

	dev_log!(
		"lifecycle",
		"[Boot] Target: {}-{}",
		std::env::consts::OS,
		std::env::consts::ARCH
	);

	// -------------------------------------------------------------------------
	// [Boot] [Environment] Validate environment before starting
	// -------------------------------------------------------------------------
	dev_log!("lifecycle", "[Boot] Validating environment...");

	match ValidateEnvironment().await {
		Err(e) => {
			dev_log!(
				"lifecycle",
				"error: [Boot] Environment validation failed: {}",
				e
			);

			return Err(format!("Environment validation failed: {}", e).into());
		},

		Ok(_) => {},
	}

	dev_log!("lifecycle", "[Boot] Environment validation passed");

	// -------------------------------------------------------------------------
	// [Boot] [Observability] Initialize metrics and tracing
	// -------------------------------------------------------------------------
	Trace!("[Boot] [Observability] Initializing observability systems...");

	// Initialize metrics with error handling
	match Metrics::GetMetrics::Initialize::Fn() {
		Err(e) => {
			dev_log!(
				"lifecycle",
				"error: [Boot] Failed to initialize metrics: {}",
				e
			);

			// Non-fatal: continue without metrics
		},

		Ok(_) => {
			dev_log!(
				"lifecycle",
				"[Boot] [Observability] Metrics system initialized"
			);
		},
	}

	// Initialize tracing with error handling
	match Tracing::TraceGenerator::Initialize::Fn(None) {
		Err(e) => {
			dev_log!(
				"lifecycle",
				"error: [Boot] Failed to initialize tracing: {}",
				e
			);

			// Non-fatal: continue without tracing
		},

		Ok(_) => {
			dev_log!(
				"lifecycle",
				"[Boot] [Observability] Tracing system initialized"
			);
		},
	}

	dev_log!(
		"lifecycle",
		"[Boot] [Observability] Observability systems initialized"
	);

	// -------------------------------------------------------------------------
	// [Boot] [Configuration] Load configuration
	// -------------------------------------------------------------------------
	Trace!("[Boot] [Configuration] Loading configuration...");

	// Keep the explicit `--Config` path so runtime configuration updates write
	// back to the same file.
	let state_config_path = config_path.clone();

	let config_manager = match ConfigurationManager::New(config_path) {
		Ok(cm) => cm,

		Err(e) => {
			dev_log!(
				"lifecycle",
				"error: [Boot] Failed to create configuration manager: {}",
				e
			);

			return Err(format!(
				"Configuration manager initialization failed: {}",
				e
			)
			.into());
		},
	};

	// Load configuration with timeout
	let configuration:std::sync::Arc<
		LibraryAir::Configuration::AirConfiguration::Struct,
	> = match tokio::time::timeout(
		Duration::from_secs(10),
		config_manager.LoadConfiguration(),
	)
	.await
	{
		Ok(Ok(config)) => {
			dev_log!(
				"lifecycle",
				"[Boot] [Configuration] Configuration loaded successfully"
			);

			std::sync::Arc::new(config)
		},

		Ok(Err(e)) => {
			dev_log!(
				"lifecycle",
				"error: [Boot] Failed to load configuration: {}",
				e
			);

			return Err(format!("Configuration load failed: {}", e).into());
		},

		Err(_) => {
			dev_log!("lifecycle", "error: [Boot] Configuration load timed out");

			return Err("Configuration load timed out".into());
		},
	};

	// Validate critical configuration values
	ValidateConfiguration(&configuration)?;

	// -------------------------------------------------------------------------
	// [Boot] [Logging] Initialize logging with the loaded configuration so
	// `Logging.FilePath`, `Logging.Level` and rotation take effect at startup.
	// -------------------------------------------------------------------------
	InitializeLoggingWithConfig(Some(configuration.as_ref()));

	// Live console gate: `Logging.ConsoleEnabled` controls `dev_log!` output
	// immediately and is updated again on every successful hot reload.
	LibraryAir::DevLog::SetConsoleEnabled(configuration.Logging.ConsoleEnabled);

	// -------------------------------------------------------------------------
	// [Boot] [Daemon] Initialize daemon lifecycle management
	// -------------------------------------------------------------------------
	Trace!("[Boot] [Daemon] Initializing daemon lifecycle management...");

	let daemon_manager = match DaemonManager::New(None) {
		Ok(dm) => dm,

		Err(e) => {
			dev_log!(
				"lifecycle",
				"error: [Boot] Failed to create daemon manager: {}",
				e
			);

			return Err(
				format!("Daemon manager initialization failed: {}", e).into()
			);
		},
	};

	// Acquire daemon lock to ensure single instance with timeout
	match tokio::time::timeout(
		Duration::from_secs(5),
		daemon_manager.AcquireLock(),
	)
	.await
	{
		Ok(Ok(_)) => {
			dev_log!(
				"lifecycle",
				"[Boot] [Daemon] Daemon lock acquired successfully"
			);
		},

		Ok(Err(e)) => {
			dev_log!(
				"lifecycle",
				"error: [Boot] Failed to acquire daemon lock: {}",
				e
			);

			dev_log!(
				"lifecycle",
				"error: [Boot] Another instance may already be running"
			);

			return Err(format!("Daemon lock acquisition failed: {}", e).into());
		},

		Err(_) => {
			dev_log!(
				"lifecycle",
				"error: [Boot] Daemon lock acquisition timed out"
			);

			return Err("Daemon lock acquisition timed out".into());
		},
	}

	// -------------------------------------------------------------------------
	// [Boot] [Health] Initialize health check system
	// -------------------------------------------------------------------------
	Trace!("[Boot] [Health] Initializing health check system...");

	let health_manager:std::sync::Arc<HealthCheckManager> =
		Arc::new(HealthCheckManager::new(None));

	dev_log!("lifecycle", "[Boot] [Health] Health check system initialized");

	// -------------------------------------------------------------------------
	// [Boot] [State] Initialize application state
	// -------------------------------------------------------------------------
	Trace!("[Boot] [State] Initializing application state...");

	let AppState:std::sync::Arc<
		LibraryAir::ApplicationState::ApplicationState::Struct,
	> = match tokio::time::timeout(
		Duration::from_secs(10),
		LibraryAir::ApplicationState::ApplicationState::Struct::New(
			configuration.clone(),
		),
	)
	.await
	{
		Ok(Ok(state)) => {
			dev_log!(
				"lifecycle",
				"[Boot] [State] Application state initialized"
			);

			Arc::new(state)
		},

		Ok(Err(e)) => {
			dev_log!(
				"lifecycle",
				"error: [Boot] Failed to initialize application state: {}",
				e
			);

			// Attempt to release lock before returning
			let _ = daemon_manager.ReleaseLock().await;

			return Err(format!(
				"Application state initialization failed: {}",
				e
			)
			.into());
		},

		Err(_) => {
			dev_log!(
				"lifecycle",
				"error: [Boot] Application state initialization timed out"
			);

			let _ = daemon_manager.ReleaseLock().await;

			return Err("Application state initialization timed out".into());
		},
	};

	health_manager.AttachApplicationState(AppState.clone());

	AppState.SetConfigurationPath(state_config_path.clone()).await;

	// -------------------------------------------------------------------------
	// [Boot] [HotReload] Wire configuration file watching and live config swap
	// -------------------------------------------------------------------------
	Trace!("[Boot] [HotReload] Starting configuration hot reload...");

	let HotReloadManager = match config_manager.ConfigPath() {
		Ok(ConfigPath) => {
			match ConfigHotReload::New(
				ConfigPath,
				configuration.as_ref().clone(),
			)
			.await
			{
				Ok(mut Manager) => {
					if let Err(e) = Manager.EnableFileWatching().await {
						dev_log!(
							"config",
							"warn: [HotReload] File watching unavailable: {}",
							e
						);
					}

					Some(Arc::new(Manager))
				},

				Err(e) => {
					dev_log!(
						"config",
						"warn: [HotReload] Initialization failed: {}",
						e
					);

					None
				},
			}
		},

		Err(e) => {
			dev_log!(
				"config",
				"warn: [HotReload] Cannot resolve configuration path: {}",
				e
			);

			None
		},
	};

	if let Some(HotReloadManager) = HotReloadManager {
		let mut Changes = HotReloadManager.SubscribeChanges();

		let ReloadHandle = {
			let HotReloadManager = HotReloadManager.clone();

			let AppStateForReload = AppState.clone();

			tokio::spawn(async move {
				loop {
					match Changes.recv().await {
						Ok(Event) => {
							if Event.success {
								let NewConfig =
									HotReloadManager.GetConfig().await;

								let OldBind = AppStateForReload
									.GetConfiguration()
									.await
									.gRPC
									.BindAddress
									.clone();

								let NewConsole =
									NewConfig.Logging.ConsoleEnabled;

								let NewBind =
									NewConfig.gRPC.BindAddress.clone();

								match AppStateForReload
									.ReplaceConfiguration(NewConfig)
									.await
								{
									Ok(()) => {
										LibraryAir::DevLog::SetConsoleEnabled(
											NewConsole,
										);

										if OldBind != NewBind {
											eprintln!(
												"[WARN] [HotReload] \
												 gRPC.BindAddress changed from \
												 {} to {}; restarting the \
												 daemon to rebind",
												OldBind, NewBind
											);

											tracing::warn!(
												"[HotReload] gRPC.BindAddress \
												 changed from {} to {}; \
												 requesting daemon restart \
												 to rebind",
												OldBind,
												NewBind
											);

											// Ask the daemon loop to shut down
											// and relaunch so the gRPC server
											// binds the new address.
											AppStateForReload.RequestRestart();
										}

										dev_log!(
											"config",
											"[HotReload] Applied live \
											 configuration ({} change(s))",
											Event.changes.len()
										);
									},

									Err(e) => {
										dev_log!(
											"config",
											"error: [HotReload] Failed to \
											 apply live configuration: {}",
											e
										);
									},
								}
							}
						},

						Err(
							tokio::sync::broadcast::error::RecvError::Lagged(
								Skipped,
							),
						) => {
							dev_log!(
								"config",
								"warn: [HotReload] Missed {} change event(s)",
								Skipped
							);
						},

						Err(
							tokio::sync::broadcast::error::RecvError::Closed,
						) => {
							break;
						},
					}
				}
			})
		};

		match AppState.RegisterBackgroundTask(ReloadHandle).await {
			Err(e) => {
				dev_log!(
					"config",
					"warn: [HotReload] Failed to register reload task: {}",
					e
				);
			},

			Ok(_) => {},
		}
	}

	// -------------------------------------------------------------------------
	// [Boot] [Services] Initialize core services
	// -------------------------------------------------------------------------
	Trace!("[Boot] [Services] Initializing core services...");

	// Initialize each service with error handling
	let auth_service:std::sync::Arc<AuthenticationService> =
		match tokio::time::timeout(
			Duration::from_secs(10),
			AuthenticationService::New(AppState.clone()),
		)
		.await
		{
			Ok(Ok(svc)) => Arc::new(svc),

			Ok(Err(e)) => {
				dev_log!(
					"lifecycle",
					"error: [Boot] Failed to initialize authentication \
					 service: {}",
					e
				);

				return Err(format!(
					"Authentication service initialization failed: {}",
					e
				)
				.into());
			},

			Err(_) => {
				dev_log!(
					"lifecycle",
					"error: [Boot] Authentication service initialization \
					 timed out"
				);

				return Err(
					"Authentication service initialization timed out".into()
				);
			},
		};

	let update_manager:std::sync::Arc<UpdateManager> =
		match tokio::time::timeout(
			Duration::from_secs(10),
			UpdateManager::new(AppState.clone()),
		)
		.await
		{
			Ok(Ok(svc)) => Arc::new(svc),

			Ok(Err(e)) => {
				dev_log!(
					"lifecycle",
					"error: [Boot] Failed to initialize update manager: {}",
					e
				);

				return Err(format!(
					"Update manager initialization failed: {}",
					e
				)
				.into());
			},

			Err(_) => {
				dev_log!(
					"lifecycle",
					"error: [Boot] Update manager initialization timed out"
				);

				return Err("Update manager initialization timed out".into());
			},
		};

	let download_manager:std::sync::Arc<DownloadManager> =
		match tokio::time::timeout(
			Duration::from_secs(10),
			DownloadManager::new(AppState.clone()),
		)
		.await
		{
			Ok(Ok(svc)) => Arc::new(svc),

			Ok(Err(e)) => {
				dev_log!(
					"lifecycle",
					"error: [Boot] Failed to initialize download manager: {}",
					e
				);

				return Err(format!(
					"Download manager initialization failed: {}",
					e
				)
				.into());
			},

			Err(_) => {
				dev_log!(
					"lifecycle",
					"error: [Boot] Download manager initialization timed out"
				);

				return Err("Download manager initialization timed out".into());
			},
		};

	let file_indexer:std::sync::Arc<FileIndexer> = match tokio::time::timeout(
		Duration::from_secs(10),
		FileIndexer::New(AppState.clone()),
	)
	.await
	{
		Ok(Ok(svc)) => Arc::new(svc),

		Ok(Err(e)) => {
			dev_log!(
				"lifecycle",
				"error: [Boot] Failed to initialize file indexer: {}",
				e
			);

			return Err(
				format!("File indexer initialization failed: {}", e).into()
			);
		},

		Err(_) => {
			dev_log!(
				"lifecycle",
				"error: [Boot] File indexer initialization timed out"
			);

			return Err("File indexer initialization timed out".into());
		},
	};

	dev_log!(
		"lifecycle",
		"[Boot] [Services] All core services initialized successfully"
	);

	// -------------------------------------------------------------------------
	// [Boot] [Health] Register services for health monitoring
	// -------------------------------------------------------------------------
	Trace!("[Boot] [Health] Registering services for health monitoring...");

	// Register each service with validation
	let service_registrations = vec![
		("authentication", HealthCheckLevel::Functional),
		("updates", HealthCheckLevel::Functional),
		("downloader", HealthCheckLevel::Functional),
		("indexing", HealthCheckLevel::Functional),
		("grpc", HealthCheckLevel::Responsive),
		("connections", HealthCheckLevel::Alive),
	];

	for (service_name, level) in service_registrations {
		match tokio::time::timeout(
			Duration::from_secs(5),
			health_manager.RegisterService(service_name.to_string(), level),
		)
		.await
		{
			Ok(result) => {
				match result {
					Ok(_) => {
						dev_log!(
							"lifecycle",
							"[Boot] [Health] Registered service: {}",
							service_name
						);
					},

					Err(e) => {
						dev_log!(
							"lifecycle",
							"warn: [Boot] Failed to register service {}: {}",
							service_name,
							e
						);

						// Non-fatal: continue without this service's health
						// checks
					},
				}
			},

			Err(_) => {
				dev_log!(
					"lifecycle",
					"warn: [Boot] Service registration timed out: {}",
					service_name
				);
			},
		}
	}

	dev_log!(
		"lifecycle",
		"[Boot] [Health] Service health monitoring configured"
	);

	// -------------------------------------------------------------------------
	// [Boot] [Vine] Initialize gRPC server
	// -------------------------------------------------------------------------
	Trace!("[Boot] [Vine] Initializing gRPC server...");

	// Parse bind address with validation. An explicit `--Bind` wins; otherwise
	// the configured `gRPC.BindAddress` is used and `DefaultBindAddress` is the
	// final fallback.
	let ConfiguredBindAddress = match bind_address {
		Some(Address) => {
			dev_log!(
				"lifecycle",
				"[Boot] [Vine] Using --Bind override: {}",
				Address
			);

			Address
		},

		None => {
			let Configured = configuration.gRPC.BindAddress.trim();

			if Configured.is_empty() {
				DefaultBindAddress.to_string()
			} else {
				dev_log!(
					"lifecycle",
					"[Boot] [Vine] Using configured gRPC.BindAddress: {}",
					Configured
				);

				Configured.to_string()
			}
		},
	};

	let bind_addr = match ResolveBindAddress(&ConfiguredBindAddress) {
		Ok(parsed) => {
			dev_log!(
				"lifecycle",
				"[Boot] [Vine] Using bind address: {}",
				parsed
			);

			parsed
		},

		Err(e) => {
			dev_log!(
				"lifecycle",
				"error: [Boot] Invalid bind address '{}': {}",
				ConfiguredBindAddress,
				e
			);

			return Err(format!("Invalid bind address: {}", e).into());
		},
	};

	// Record the address the server is about to bind so health checks probe
	// the live listener rather than a later configuration edit.
	AppState.SetBindAddress(bind_addr.to_string()).await;

	// Route-aware bind assertion: refuses a non-loopback bind address on
	// loopback-only routes and requires TLS on remote routes before creating
	// the gRPC server.
	let RoutePolicy = ::Vine::Route::Policy_From_Env();

	if let Err(Error) =
		::Vine::Route::Assert_Bind(bind_addr, "Air", &RoutePolicy)
	{
		dev_log!(
			"lifecycle",
			"error: [Boot] [Vine] Route policy refused bind address {}: {}",
			bind_addr,
			Error
		);

		return Err(Error.into());
	}

	dev_log!(
		"lifecycle",
		"[Boot] [Vine] Configuring gRPC server on {}",
		bind_addr
	);

	// Per-session shared-secret authentication, route policy and optional TLS.
	let _SessionToken = ::Vine::Security::SessionToken();

	let interceptor =
		::Vine::Server::Security::SessionInterceptor::FromPolicy(&RoutePolicy);

	let mut builder = match ::Vine::Security::ServerTLSFromEnv()? {
		Some(tls) => {
			tonic::transport::Server::builder()
				.tls_config(tls)
				.map_err(|e| format!("Failed to configure Vine TLS: {}", e))?
		},

		None => tonic::transport::Server::builder(),
	};

	dev_log!(
		"lifecycle",
		"[Vine] Session authentication enabled; TLS={}",
		::Vine::Security::TLSEnabled()
	);

	// Create gRPC service implementation with all dependencies
	let vine_service = AirVinegRPCService::new(
		AppState.clone(),
		auth_service.clone(),
		update_manager.clone(),
		download_manager.clone(),
		file_indexer.clone(),
	);

	// Create a oneshot channel to signal server shutdown
	let (shutdown_tx, shutdown_rx) = tokio::sync::oneshot::channel::<()>();

	let svc = AirServiceServer::with_interceptor(vine_service, interceptor);

	let router = builder.add_service(svc);

	// Bind through Vine's shared helper: it applies `Route::Assert_Bind`,
	// wraps the listener with `ConnectionLimit::Limit`
	// (`Constants::MaxConnections` / `ConnectionTimeout`) and spawns
	// `serve_with_incoming_shutdown` on the OS-bound endpoint.
	let server_handle = match ::Vine::Server::SpawnBindTaskWithShutdown::Fn(
		"Air".to_string(),
		bind_addr,
		router,
		async move {
			// Wait for shutdown signal from main
			let _ = shutdown_rx.await;

			dev_log!(
				"lifecycle",
				"[Vine] Shutdown signal received, stopping server..."
			);
		},
	) {
		Ok(Handle) => Handle,

		Err(Error) => {
			dev_log!(
				"lifecycle",
				"error: [Boot] [Vine] Failed to bind gRPC server on {}: {}",
				bind_addr,
				Error
			);

			let _ = daemon_manager.ReleaseLock().await;

			return Err(Error.into());
		},
	};

	dev_log!(
		"lifecycle",
		"[Vine] gRPC server listening on {}",
		server_handle.Endpoint
	);

	// Wait a bit for the server to start
	tokio::time::sleep(Duration::from_millis(100)).await;

	// Check if server task panicked or failed early
	if server_handle.Completion.is_finished() {
		dev_log!("lifecycle", "error: [Boot] gRPC server failed to start");

		let _ = daemon_manager.ReleaseLock().await;

		return Err("gRPC server failed to start".into());
	}

	// -------------------------------------------------------------------------
	// [Boot] [Monitoring] Start background monitoring tasks
	// -------------------------------------------------------------------------
	Trace!("[Boot] [Monitoring] Starting background monitoring tasks...");

	// Start connection monitoring background task
	let connection_monitor_handle:tokio::task::JoinHandle<()> = tokio::spawn({
		let AppState = AppState.clone();

		let health_manager = health_manager.clone();

		async move {
			// Check every minute
			let mut interval = interval(Duration::from_secs(60));

			loop {
				interval.tick().await;

				// Update resource usage with error handling
				match AppState.UpdateResourceUsage().await {
					Err(e) => {
						dev_log!(
							"lifecycle",
							"warn: [ConnectionMonitor] Failed to update \
							 resource usage: {}",
							e
						);
					},

					Ok(_) => {},
				}

				// Get resource metrics
				let resources = AppState.GetResourceUsage().await;

				// Record metrics
				let metrics_collector = Metrics::GetMetrics::Fn();

				metrics_collector.UpdateResourceMetrics(
					(resources.MemoryUsageMb * 1024.0 * 1024.0) as u64, // Convert MB to bytes

					resources.CPUUsagePercent,

					AppState.GetActiveConnectionCount().await as u64,

					0, // Thread count: Requires tokio runtime metrics integration
				);

				// Clean up stale connections (5 minute timeout)
				match AppState.CleanupStaleConnections(300).await {
					Err(e) => {
						dev_log!(
							"lifecycle",
							"warn: [ConnectionMonitor] Failed to cleanup \
							 stale connections: {}",
							e
						);
					},

					Ok(_) => {},
				}

				// Perform health checks
				match health_manager.CheckService("connections").await {
					Ok(_) => {},
					Err(e) => {
						dev_log!(
							"lifecycle",
							"warn: [ConnectionMonitor] Health check failed: {}",
							e
						);

						// Record metrics for failed health check
						let metrics_collector = Metrics::GetMetrics::Fn();

						metrics_collector
							.RecordRequestFailure("health_check_failed", 0.0);
					},
				}

				dev_log!(
					"lifecycle",
					"[ConnectionMonitor] Active connections: {}",
					AppState.GetActiveConnectionCount().await
				);
			}
		}
	});

	// Register background task with error handling
	match AppState.RegisterBackgroundTask(connection_monitor_handle).await {
		Err(e) => {
			dev_log!(
				"lifecycle",
				"warn: [Boot] Failed to register connection monitor: {}",
				e
			);

			// Non-fatal: continue monitoring may not be tracked
		},

		Ok(_) => {},
	}

	// Start health monitoring background task
	let health_monitor_handle:tokio::task::JoinHandle<()> = tokio::spawn({
		let health_manager = health_manager.clone();

		async move {
			// Check every 30 seconds
			let mut interval = interval(Duration::from_secs(30));

			loop {
				interval.tick().await;

				// Perform comprehensive health checks
				let services = [
					"authentication",
					"updates",
					"downloader",
					"indexing",
					"grpc",
				];

				for service in services.iter() {
					match health_manager.CheckService(service).await {
						Err(e) => {
							dev_log!(
								"lifecycle",
								"warn: [HealthMonitor] Health check failed \
								 for {}: {}",
								service,
								e
							);
						},

						Ok(_) => {},
					}
				}

				// Log overall health status
				let overall_health = health_manager.GetOverallHealth().await;

				dev_log!(
					"lifecycle",
					"[HealthMonitor] Overall health: {:?}",
					overall_health
				);
			}
		}
	});

	// Register health monitoring task with error handling
	match AppState.RegisterBackgroundTask(health_monitor_handle).await {
		Err(e) => {
			dev_log!(
				"lifecycle",
				"warn: [Boot] Failed to register health monitor: {}",
				e
			);

			// Non-fatal: continue monitoring may not be tracked
		},

		Ok(_) => {},
	}

	// -------------------------------------------------------------------------
	// [Boot] [Startup] Start services
	// -------------------------------------------------------------------------
	Trace!("[Boot] [Startup] Starting background services...");

	// Start background tasks for services that support it
	let _ = auth_service.StartBackgroundTasks().await?;

	let _ = update_manager.StartBackgroundTasks().await?;

	let _ = download_manager.StartBackgroundTasks().await?;

	// FileIndexer does not have background tasks, it's used directly
	let _indexing_handle = None::<tokio::task::JoinHandle<()>>;

	// Publish the effective bind address and config path for CLI invocations
	// (the CLI may be a separate process started with `--Bind`/`--Config`).
	WriteDaemonState(&bind_addr.to_string(), state_config_path.as_deref());

	dev_log!("lifecycle", "[Boot] [Startup] All services started successfully");

	// -------------------------------------------------------------------------
	// [Runtime] Run server and wait for shutdown
	// -------------------------------------------------------------------------
	dev_log!("lifecycle", "===========================================");

	dev_log!("lifecycle", "[Runtime] Air Daemon is now running");

	dev_log!(
		"lifecycle",
		"[Runtime] Listening on {} for Mountain connections",
		bind_addr
	);

	dev_log!("lifecycle", "[Runtime] Protocol Version: {}", ProtocolVersion);

	dev_log!("lifecycle", "[Runtime] Cocoon Port: 50052");

	dev_log!("lifecycle", "===========================================");

	dev_log!("lifecycle", "");

	dev_log!("lifecycle", "Running. Press Ctrl+C to stop.");

	dev_log!("lifecycle", "");

	// Wait for a shutdown signal or a restart request from the gRPC service.
	let mut RestartAfterShutdown = false;

	tokio::select! {
		_ = WaitForShutdownSignal() => {},

		_ = AppState.WaitForRestartRequest() => {
			RestartAfterShutdown = true;

			dev_log!(
				"lifecycle",

				"[Shutdown] Restart requested via gRPC; shutting down for \
				 relaunch"
			);
		},
	}

	// Signal gRPC server to shut down
	dev_log!("lifecycle", "[Shutdown] Signaling gRPC server to stop...");

	let _ = shutdown_tx.send(());

	// Await the server task to finish with timeout
	match tokio::time::timeout(
		Duration::from_secs(30),
		server_handle.Completion,
	)
	.await
	{
		Ok(Ok(Ok(_))) => {
			dev_log!("lifecycle", "[Shutdown] gRPC server stopped normally");
		},

		Ok(Ok(Err(e))) => {
			dev_log!(
				"lifecycle",
				"warn: [Shutdown] gRPC server stopped with error: {}",
				e
			);
		},

		Ok(Err(e)) => {
			dev_log!(
				"lifecycle",
				"warn: [Shutdown] gRPC server task panicked: {:?}",
				e
			);
		},

		Err(_) => {
			dev_log!(
				"lifecycle",
				"warn: [Shutdown] gRPC server shutdown timed out"
			);
		},
	}

	// -------------------------------------------------------------------------
	// [Shutdown] Graceful shutdown
	// -------------------------------------------------------------------------
	dev_log!("lifecycle", "===========================================");

	dev_log!("lifecycle", "[Shutdown] Initiating graceful shutdown...");

	dev_log!("lifecycle", "===========================================");

	// Stop all background tasks with timeout
	dev_log!("lifecycle", "[Shutdown] Stopping background tasks...");

	match tokio::time::timeout(Duration::from_secs(10), async {
		AppState.StopAllBackgroundTasks().await
	})
	.await
	{
		Err(_) => {
			dev_log!(
				"lifecycle",
				"warn: [Shutdown] Background tasks stop timed out or failed"
			);
		},

		Ok(_) => {},
	}

	// Stop background services
	dev_log!("lifecycle", "[Shutdown] Stopping background services...");

	auth_service.StopBackgroundTasks().await;

	update_manager.StopBackgroundTasks().await;

	download_manager.StopBackgroundTasks().await;

	// Log final statistics
	dev_log!("lifecycle", "[Shutdown] Collecting final statistics...");

	let metrics = AppState.GetMetrics().await;

	let resources = AppState.GetResourceUsage().await;

	let health_stats:HealthStatistics =
		health_manager.GetHealthStatistics().await;

	// Get final metrics data
	let metrics_data = Metrics::GetMetrics::Fn().GetMetricsData();

	dev_log!("lifecycle", "===========================================");

	dev_log!("lifecycle", "[Shutdown] Final Statistics");

	dev_log!("lifecycle", "===========================================");

	dev_log!("lifecycle", "[Shutdown] Requests:");

	dev_log!("lifecycle", " - Successful: {}", metrics.SuccessfulRequest);

	dev_log!("lifecycle", " - Failed: {}", metrics.FailedRequest);

	dev_log!("lifecycle", "[Shutdown] Metrics:");

	dev_log!(
		"lifecycle",
		"  - Success rate: {:.2}%",
		metrics_data.SuccessRate()
	);

	dev_log!("lifecycle", "  - Error rate: {:.2}%", metrics_data.ErrorRate());

	dev_log!("lifecycle", "[Shutdown] Resources:");

	dev_log!("lifecycle", "  - Memory: {:.2} MB", resources.MemoryUsageMb);

	dev_log!("lifecycle", "  - CPU: {:.2}%", resources.CPUUsagePercent);

	dev_log!("lifecycle", "[Shutdown] Health:");

	dev_log!(
		"lifecycle",
		"  - Overall: {:.2}%",
		health_stats.OverallHealthPercentage()
	);

	dev_log!(
		"lifecycle",
		"  - Healthy services: {}/{}",
		health_stats.HealthyServices,
		health_stats.TotalServices
	);

	dev_log!("lifecycle", "===========================================");

	// Release daemon lock
	dev_log!("lifecycle", "[Shutdown] Releasing daemon lock...");

	match daemon_manager.ReleaseLock().await {
		Err(e) => {
			dev_log!(
				"lifecycle",
				"warn: [Shutdown] Failed to release daemon lock: {}",
				e
			);
		},

		Ok(_) => {},
	}

	dev_log!("lifecycle", "[Shutdown] All services stopped");

	dev_log!("lifecycle", "[Shutdown] Air Daemon has shut down gracefully");

	dev_log!("lifecycle", "===========================================");

	// Remove the state file before any relaunch so a new daemon starts clean.
	RemoveDaemonState();

	if RestartAfterShutdown {
		match std::env::current_exe() {
			Ok(Executable) => {
				let Args:Vec<std::ffi::OsString> =
					std::env::args_os().skip(1).collect();

				match std::process::Command::new(&Executable)
					.args(&Args)
					.spawn()
				{
					Ok(Child) => {
						dev_log!(
							"lifecycle",
							"[Restart] Relaunched Air daemon (PID {})",
							Child.id()
						);
					},

					Err(e) => {
						eprintln!(
							"[ERROR] [Restart] Failed to relaunch daemon: {}",
							e
						);

						tracing::error!(
							"[Restart] Failed to relaunch daemon: {}",
							e
						);

						dev_log!(
							"lifecycle",
							"error: [Restart] Failed to relaunch daemon: {}",
							e
						);
					},
				}
			},

			Err(e) => {
				eprintln!(
					"[ERROR] [Restart] Cannot resolve current executable: {}",
					e
				);

				tracing::error!(
					"[Restart] Cannot resolve current executable: {}",
					e
				);

				dev_log!(
					"lifecycle",
					"error: [Restart] Cannot resolve current executable: {}",
					e
				);
			},
		}
	}

	Ok(())
}

/// Validate the runtime environment before starting the daemon.
///
/// Rejects an empty `HOME` when the variable is set and checks that the
/// platform temporary directory is writable with a temporary probe file.
///
/// # Errors
///
/// Returns an error string when `HOME` is empty or the temporary-directory
/// probe write fails.
///
/// # FUTURE Enhancements
/// - Check disk space availability
/// - Validate network connectivity
/// - Check file system permissions
/// - Verify required executables exist
/// - Validate system resources (CPU, RAM)
async fn ValidateEnvironment() -> Result<(), String> {
	// Validate OS and architecture
	dev_log!(
		"lifecycle",
		"[Environment] OS: {}, Arch: {}",
		std::env::consts::OS,
		std::env::consts::ARCH
	);

	// Validate required environment variables
	match std::env::var("HOME") {
		Ok(home) => {
			if home.is_empty() {
				return Err("HOME environment variable is not set".to_string());
			}
		},

		Err(_) => {},
	}

	// Verify the platform temporary directory is writable with a probe file.
	// `std::env::temp_dir()` is `/tmp` (or `$TMPDIR`) on Unix and `%TEMP%` on
	// Windows, so the probe follows the platform instead of assuming a POSIX
	// root.
	let lock_path = std::env::temp_dir()
		.join(format!("Air-test-lock-{}.tmp", std::process::id()));

	if std::fs::write(&lock_path, b"test").is_err() {
		return Err(format!(
			"Cannot write to temporary directory {}",
			lock_path.display()
		));
	}

	let _ = std::fs::remove_file(&lock_path);

	Ok(())
}

/// Validate critical configuration values.
///
/// Performs no checks: it logs that the configuration passed basic validation
/// and returns `Ok(())`.
fn ValidateConfiguration(_config:&Struct) -> Result<(), String> {
	// No checks are performed; log only.
	dev_log!("lifecycle", "[Config] Configuration passed basic validation");

	Ok(())
}

/// Entry point: runs `RunDaemon` on the Tokio runtime and propagates its error.
#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
	let Outcome = RunDaemon().await;

	Logging::ContextLogger::ShutdownLogger();

	Outcome
}

#[cfg(test)]
mod Test {
	use LibraryAir::CLI::CommandTypes::Command::Enum as Command;

	use super::{ResolveBindAddress, ValidateCommand};

	/// Literal socket addresses parse directly, including IPv6, and invalid
	/// addresses return an error naming the input.
	#[test]
	fn resolves_literal_bind_addresses() {
		assert_eq!(
			ResolveBindAddress("[::1]:50053")
				.map(|Address| Address.to_string()),
			Ok("[::1]:50053".to_string())
		);

		assert_eq!(
			ResolveBindAddress("127.0.0.1:0")
				.map(|Address| Address.to_string()),
			Ok("127.0.0.1:0".to_string())
		);

		assert_eq!(
			ResolveBindAddress("0.0.0.0:50053")
				.map(|Address| Address.to_string()),
			Ok("0.0.0.0:50053".to_string())
		);

		let Error = ResolveBindAddress("not a bind address")
			.expect_err("invalid bind address must be refused");

		assert!(Error.contains("Invalid bind address"), "{Error}");
	}

	/// Only a `Status` service filter is validated: empty and overlong names
	/// are refused while other commands pass unchanged.
	#[test]
	fn validates_only_status_service_names() {
		let Valid = Command::Status {
			service:Some("grpc".to_string()),

			verbose:false,

			json:false,
		};

		assert!(ValidateCommand(&Valid).is_ok());

		let Unfiltered =
			Command::Status { service:None, verbose:false, json:false };

		assert!(ValidateCommand(&Unfiltered).is_ok());

		let Empty = Command::Status {
			service:Some(String::new()),

			verbose:false,

			json:false,
		};

		assert!(ValidateCommand(&Empty).is_err());

		let Overlong = Command::Status {
			service:Some("x".repeat(65)),

			verbose:false,

			json:false,
		};

		assert!(ValidateCommand(&Overlong).is_err());

		let Metrics =
			Command::Metrics { json:true, service:Some("x".repeat(65)) };

		assert!(ValidateCommand(&Metrics).is_ok());
	}
}
