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
pub(crate) async fn Fn(cmd:Command) -> Result<(), Box<dyn std::error::Error>> {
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
						ConfigurationManager::New::Fn(DaemonConfigPathFromState())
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
							let Manager = ConfigurationManager::New::Fn(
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
							ConfigurationManager::New::Fn(Some(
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
						ConfigurationManager::New::Fn(DaemonConfigPathFromState())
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
						ConfigurationManager::ExportToJSON::Fn(&configuration)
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
						ConfigurationManager::New::Fn(DaemonConfigPathFromState())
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

use crate::*;
use crate::Support::Cli::{AttemptDaemonConnection::Fn as AttemptDaemonConnection, ConfigSections::Const as ConfigSections, ConfigurationSectionUpdates::Fn as ConfigurationSectionUpdates, ConnectDaemonProvider::Fn as ConnectDaemonProvider, ValidateCommand::Fn as ValidateCommand};
use crate::Support::Log::{FollowLogFile::Fn as FollowLogFile, PrintLogTail::Fn as PrintLogTail, ResolveLogFile::Fn as ResolveLogFile};
use crate::Support::State::DaemonConfigPathFromState::Fn as DaemonConfigPathFromState;
