//! # LibraryAir::Binary::Daemon::RunDaemon: run the Air daemon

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
pub(crate) async fn Fn() -> Result<(), Box<dyn std::error::Error + Send + Sync>>
{
	// -------------------------------------------------------------------------
	// [Boot] [Telemetry] Bring up shared OTLP telemetry so any
	// boot error captured from this point lands in the project. No-op in
	// release builds and when `Capture=false`. Idempotent.
	// -------------------------------------------------------------------------
	Common::Telemetry::Initialize::Fn(
		Common::Telemetry::Tier::TelemetryTier::Air,
	)
	.await;

	// -------------------------------------------------------------------------
	// [Boot] [Args] Parse command line arguments before logging setup so a
	// daemon start can apply the configured `Logging.*` settings. CLI commands
	// keep the environment-only logging setup.
	// -------------------------------------------------------------------------
	Trace!("[Boot] [Args] Parsing command line arguments...");

	let Parsed = CLIRoot::parse();

	let (config_path, bind_address) = match RunCLI(Parsed.Verb) {
		Ok(CLIOutcome::Command(cmd)) => {
			InitializeLogging();

			dev_log!("lifecycle", "[Boot] CLI command detected, executing...");

			match HandleCommand(cmd).await {
				Ok(()) => {
					dev_log!(
						"lifecycle",
						"[Boot] CLI command completed successfully"
					);

					LibraryAir::Logging::ContextLogger::Context::ShutdownLogger::Fn();

					std::process::exit(0);
				},

				Err(e) => {
					Hosted::BestEffort_Stderr!("Error: {}\n", e);

					LibraryAir::Logging::ContextLogger::Context::ShutdownLogger::Fn();

					std::process::exit(1);
				},
			}
		},

		Ok(CLIOutcome::Daemon { Config, Bind }) => (Config, Bind),

		Err(Cause) => {
			InitializeLogging();

			Hosted::BestEffort_Stderr!("Error: {}\n", Cause);

			LibraryAir::Logging::ContextLogger::Context::ShutdownLogger::Fn();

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
		option_env!("BUILD_TIMESTAMP").unwrap_or("unknown")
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

	let config_manager = match ConfigurationManager::New::Fn(config_path) {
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
		LibraryAir::Configuration::AirConfiguration::ConfigurationAirConfiguration,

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
	ValidateConfiguration(&configuration, bind_address.as_deref())?;

	// -------------------------------------------------------------------------
	// [Boot] [Logging] Initialize logging with the loaded configuration so
	// `Logging.FilePath`, `Logging.Level` and rotation take effect at startup.
	// -------------------------------------------------------------------------
	InitializeLoggingWithConfig(Some(configuration.as_ref()));

	// Live console gate: `Logging.ConsoleEnabled` controls `dev_log!` output
	// immediately and is updated again on every successful hot reload.
	LibraryAir::DevLog::SetConsoleEnabled::Fn(
		configuration.Logging.ConsoleEnabled,
	);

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

	let health_manager: std::sync::Arc<HealthCheckManager> =
		Arc::new(HealthCheckManager::new(None));

	dev_log!("lifecycle", "[Boot] [Health] Health check system initialized");

	// -------------------------------------------------------------------------
	// [Boot] [State] Initialize application state
	// -------------------------------------------------------------------------
	Trace!("[Boot] [State] Initializing application state...");

	let AppState:std::sync::Arc<
		LibraryAir::ApplicationState::ApplicationState::ApplicationStateApplicationState,

	> = match tokio::time::timeout(
		Duration::from_secs(10),

		LibraryAir::ApplicationState::ApplicationState::ApplicationStateApplicationState::New(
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
					A!(Manager.EnableFileWatching().await |> Best_Effort(|e| dev_log!(
						"config",

						"warn: [HotReload] File watching unavailable: {}",

						e
					)));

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

			Hosted::Execution::Spawn::Owned(
				Hosted::Execution::Lane::ExecutionLane::Background,
				async move {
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
										LibraryAir::DevLog::SetConsoleEnabled::Fn(
											NewConsole,
										);

										if OldBind != NewBind {
											Hosted::BestEffort_Stderr!(
												"[WARN] [HotReload] \
												 gRPC.BindAddress changed from \
												 {} to {}; restarting the \
												 daemon to rebind",
												OldBind,

												NewBind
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
				},
			)
			.expect("Hosted::Execution spawn requires a Tokio runtime")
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
	let auth_service: std::sync::Arc<AuthenticationService> =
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

	let update_manager: std::sync::Arc<UpdateManager> =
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

	let download_manager: std::sync::Arc<DownloadManager> =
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

	let file_indexer: std::sync::Arc<FileIndexer> = match tokio::time::timeout(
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
	// [Boot] [Indexing] Start the background indexing lifecycle over the shared
	// file index that the gRPC indexing/search handlers also read.
	// -------------------------------------------------------------------------
	let BackgroundIndexingContext:Arc<
		LibraryAir::Indexing::Background::Max::BackgroundIndexerContext::MaxBackgroundIndexerContext,

	> = Arc::new(
		LibraryAir::Indexing::Background::Max::BackgroundIndexerContext::MaxBackgroundIndexerContext::new(
			AppState.clone(),

			file_indexer.file_index.clone(),
		),
	);

	let BackgroundWatchPaths:Vec<std::path::PathBuf> = match LibraryAir::Configuration::ConfigurationManager::ConfigurationConfigurationManager::ExpandPath(
		&configuration.Indexing.IndexDirectory,
	) {
		Ok(Directory) if Directory.exists() => vec![Directory],

		_ => Vec::new(),
	};

	match LibraryAir::Indexing::Background::Background::StartAll::Fn(
		BackgroundIndexingContext.clone(),
		BackgroundWatchPaths,
	)
	.await
	{
		Ok((_WatcherHandle, _PeriodicHandle)) => {
			dev_log!(
				"lifecycle",
				"[Boot] [Indexing] Background indexing started (enabled={})",
				configuration.Indexing.Enabled
			);
		},

		Err(e) => {
			dev_log!(
				"lifecycle",
				"warn: [Boot] [Indexing] Background indexing failed to start: \
				 {}",
				e
			);
		},
	}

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
	let RoutePolicy = Vine::Route::PolicyResolve::Policy_From_Env::Fn();

	if let Err(Error) =
		Vine::Route::Guard::Assert_Bind::Fn(bind_addr, "Air", &RoutePolicy)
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
	let _SessionToken = Vine::Security::Token::SessionToken::Fn();

	let interceptor =
		Vine::Server::Security::SessionInterceptor::Struct::FromPolicy(
			&RoutePolicy,
		);

	let mut builder = match Vine::Security::TLS::ServerTLSFromEnv::Fn()? {
		Some(tls) => {
			A!((tonic::transport::Server::builder()
				.tls_config(tls)) |> Context("Failed to configure Vine TLS"))?
		},

		None => tonic::transport::Server::builder(),
	};

	dev_log!(
		"lifecycle",
		"[Vine] Session authentication enabled; TLS={}",
		Vine::Security::TLS::TLSEnabled::Fn()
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

	let router = builder.add_service(AirServiceServer::with_interceptor(
		vine_service,
		interceptor,
	));

	// Bind through Vine's shared helper: it applies `Route::Assert_Bind`,
	// wraps the listener with `ConnectionLimit::Limit`
	// (`Constants::MaxConnections` / `ConnectionTimeout`) and spawns
	// `serve_with_incoming_shutdown` on the OS-bound endpoint.
	let server_handle = match Vine::Server::SpawnBindTaskWithShutdown::Fn(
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
	let connection_monitor_handle: tokio::task::JoinHandle<()> =
		Hosted::Execution::Spawn::Owned(
			Hosted::Execution::Lane::ExecutionLane::Background,
			{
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
								let metrics_collector =
									Metrics::GetMetrics::Fn();

								metrics_collector.RecordRequestFailure(
									"health_check_failed",
									0.0,
								);
							},
						}

						dev_log!(
							"lifecycle",
							"[ConnectionMonitor] Active connections: {}",
							AppState.GetActiveConnectionCount().await
						);
					}
				}
			},
		)
		.expect("Hosted::Execution spawn requires a Tokio runtime");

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
	let health_monitor_handle: tokio::task::JoinHandle<()> =
		Hosted::Execution::Spawn::Owned(
			Hosted::Execution::Lane::ExecutionLane::Background,
			{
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
						let overall_health =
							health_manager.GetOverallHealth().await;

						dev_log!(
							"lifecycle",
							"[HealthMonitor] Overall health: {:?}",
							overall_health
						);
					}
				}
			},
		)
		.expect("Hosted::Execution spawn requires a Tokio runtime");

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

	dev_log!(
		"lifecycle",
		"[Runtime] Cocoon Port: {}",
		Common::Generated::Endpoint::CocoongRPC_DefaultPort
	);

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

	LibraryAir::Indexing::Background::Background::StopAll::Fn(
		&BackgroundIndexingContext,
	)
	.await;

	auth_service.StopBackgroundTasks().await;

	update_manager.StopBackgroundTasks().await;

	download_manager.StopBackgroundTasks().await;

	// Log final statistics
	dev_log!("lifecycle", "[Shutdown] Collecting final statistics...");

	let metrics = AppState.GetMetrics().await;

	let resources = AppState.GetResourceUsage().await;

	let health_stats_container = health_manager.GetHealthStatistics().await;

	let health_stats = &health_stats_container.Body;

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
				let Args: Vec<std::ffi::OsString> =
					std::env::args_os().skip(1).collect();

				let Specification =
					Hosted::Process::Specification::New(Executable.clone())
						.With_Arguments(
							Args.iter().map(|Each| {
								Each.to_string_lossy().into_owned()
							}),
						);

				match Hosted::Process::Spawn::Live(
					&Specification,

					Hosted::Platform::Process::Ownership::Policy::Enum::Detached,

					None,
				) {
					Ok(Child) => {
						dev_log!(
							"lifecycle",

							"[Restart] Relaunched Air daemon (PID {})",

							Child.PID()
						);
					},

					Err(e) => {
						Hosted::BestEffort_Stderr!(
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
				Hosted::BestEffort_Stderr!(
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

use LibraryAir::dev_log;

use crate::{
	Support::{
		Address::ResolveBindAddress::Fn as ResolveBindAddress,
		CLI::HandleCommand::Fn as HandleCommand,
		Logging::{
			InitializeLogging::Fn as InitializeLogging,
			InitializeLoggingWithConfig::Fn as InitializeLoggingWithConfig,
		},
		State::{
			RemoveDaemonState::Fn as RemoveDaemonState,
			WriteDaemonState::Fn as WriteDaemonState,
		},
	},
	*,
};
use super::{
	ValidateConfiguration::Fn as ValidateConfiguration,
	ValidateEnvironment::Fn as ValidateEnvironment,
	WaitForShutdownSignal::Fn as WaitForShutdownSignal,
};
