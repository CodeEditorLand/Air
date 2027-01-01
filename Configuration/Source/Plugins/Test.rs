//! # LibraryAir::Plugins::Test: plugin module unit tests
//!
//! ## Contract
//!
//! - Proves: a new manager lists no plugins, `register` adds `TestPlugin` with
//!   id `test`, `start`/`stop` move it between `Running` and `Loaded`,
//!   `VersionSatisfies` accepts the three compatible pairs and rejects `0.9.0`
//!   against `1.0.0`, `PluginMessage::validate` accepts a valid message,
//!   `APIVersion` 1.0.0 is compatible with 1.1.0 and not 2.0.0,
//!   `PluginSandboxConfig::default` enables the sandbox with a 128 MB cap and
//!   no network or filesystem, and `ValidatePlugin` returns `Valid`.
//! - Proves inter-plugin messaging enforces the sender's declared `InterPlugin`
//!   permissions (exact target/action, `*` wildcard, denied without a grant),
//!   delivered messages are recorded in `GetMessageQueue`, malformed
//!   permissions and sandbox configs are refused by `register` and
//!   `CreateSandbox`, and `ValidatePlugin` reports an invalid permission.
//! - Proves: an absent optional dependency does not block registration while a
//!   registered optional dependency must satisfy its version bounds.
//! - Proves the pure sandbox policy: MB-to-byte, percent-to-hundredths and
//!   seconds-to-`Duration` conversions (clamped, `None` unbounded), the Windows
//!   Job Object flag/memory/CPU/timeout policy for default, uncapped and
//!   disabled configs, and the macOS `sandbox-exec` profile for network,
//!   filesystem scope, path escaping, control-character refusal and disabled
//!   configs.
//! - Refuses: nothing at this level; assertions fail the test run.
//!
//! ## Limits
//!
//! - `TestPlugin` leaks one `PluginMetadata` per `test_metadata()` call with
//!   `Box::leak`; the leak is bounded by the test run.
//!
//! Test harness: the `Test` module holds one fixture (`TestPlugin` plus
//! `test_metadata`) shared by the cases; splitting would change fixture
//! identity.

#[cfg(test)]
mod Test {
	/// Test fixture implementing `Plugin` and `PluginHooks`; its metadata comes
	/// from the leaked `test_metadata` value.
	struct TestPlugin;

	/// Return a leaked static `PluginMetadata` fixture with id `test` and
	/// version `1.0.0`.
	///
	/// Uses `Box::leak` to create static metadata.
	fn test_metadata() -> &'static PluginMetadata {
		Box::leak(Box::new(PluginMetadata {
			MaxAirVersion: None,
			MinAirVersion: "0.0.1".to_string(),
			author: "Test".to_string(),
			capabilities: vec![],
			dependencies: vec![],
			description: "A test plugin".to_string(),
			id: "test".to_string(),
			name: "Test Plugin".to_string(),
			version: "1.0.0".to_string(),
		}))
	}

	#[async_trait]
	impl PluginHooks for TestPlugin {}

	#[async_trait]
	impl Plugin for TestPlugin {
		fn metadata(&self) -> &PluginMetadata { test_metadata() }
	}

	/// Test fixture with per-instance metadata, declared permissions and an
	/// optional sandbox config; `Message` echoes the payload back to the
	/// sender under the `reply` action.
	struct PeerPlugin {
		metadata: PluginMetadata,

		permissions: Vec<PluginPermission>,

		sandbox: Option<PluginSandboxConfig>,
	}

	#[async_trait]
	impl PluginHooks for PeerPlugin {}

	#[async_trait]
	impl Plugin for PeerPlugin {
		fn metadata(&self) -> &PluginMetadata { &self.metadata }

		fn permissions(&self) -> Vec<PluginPermission> {
			self.permissions.clone()
		}

		fn SandboxConfig(&self) -> PluginSandboxConfig {
			self.sandbox.clone().unwrap_or_default()
		}

		async fn Message(
			&self,

			_from: &str,

			message: &PluginMessage,
		) -> crate::Result<PluginMessage> {
			Ok(PluginMessage::new(
				self.metadata.id.clone(),
				message.from.clone(),
				"reply".to_string(),
				message.data.clone(),
			))
		}
	}

	/// Build a registered-plugin fixture with id `id`, declared `permissions`
	/// and the default sandbox config.
	fn peer(
		id: &str,

		permissions: Vec<PluginPermission>,
	) -> Arc<Box<dyn Plugin>> {
		peer_with_sandbox(id, permissions, None)
	}

	/// Build a registered-plugin fixture with an optional sandbox override.
	fn peer_with_sandbox(
		id: &str,

		permissions: Vec<PluginPermission>,

		sandbox: Option<PluginSandboxConfig>,
	) -> Arc<Box<dyn Plugin>> {
		Arc::new(Box::new(PeerPlugin {
			metadata: PluginMetadata {
				MaxAirVersion: None,

				MinAirVersion: "0.0.1".to_string(),

				author: "Test".to_string(),

				capabilities: vec![],

				dependencies: vec![],

				description: "A peer test plugin".to_string(),

				id: id.to_string(),

				name: format!("Plugin {}", id),

				version: "1.0.0".to_string(),
			},

			permissions,

			sandbox,
		}) as Box<dyn Plugin>)
	}

	/// Assertion: a new manager lists no plugins.
	#[tokio::test]
	async fn test_plugin_manager_creation() {
		assert!(
			PluginManager::new("0.0.1".to_string())
				.ListPlugins()
				.await
				.unwrap()
				.is_empty()
		);
	}

	/// Assertion: registering `TestPlugin` succeeds and lists one plugin with
	/// id `test`.
	#[tokio::test]
	async fn test_plugin_registration() {
		let manager = PluginManager::new("0.0.1".to_string());

		assert!(
			manager
				.register(
					Arc::new(Box::new(TestPlugin) as Box<dyn Plugin>).clone()
				)
				.await
				.is_ok()
		);

		let plugins = manager.ListPlugins().await.unwrap();

		assert_eq!(plugins.len(), 1);

		assert_eq!(plugins[0].id, "test");
	}

	/// Assertion: `start` moves the plugin to `Running` and `stop` returns it
	/// to `Loaded`.
	#[tokio::test]
	async fn test_plugin_lifecycle() {
		let manager = PluginManager::new("0.0.1".to_string());

		manager
			.register(Arc::new(Box::new(TestPlugin) as Box<dyn Plugin>).clone())
			.await
			.unwrap();

		assert!(manager.start("test").await.is_ok());

		assert_eq!(
			manager.ListPlugins().await.unwrap()[0].state,
			PluginState::Running
		);

		assert!(manager.stop("test").await.is_ok());

		assert_eq!(
			manager.ListPlugins().await.unwrap()[0].state,
			PluginState::Loaded
		);
	}

	/// Assertion: `VersionSatisfies` accepts the three compatible pairs and
	/// rejects `0.9.0` against `1.0.0`.
	#[tokio::test]
	async fn test_version_satisfaction() {
		let manager = PluginManager::new("1.0.0".to_string());

		assert!(manager.VersionSatisfies("1.0.0", "0.0.1"));

		assert!(manager.VersionSatisfies("1.2.0", "1.0.0"));

		assert!(manager.VersionSatisfies("1.0.5", "1.0.0"));

		assert!(!manager.VersionSatisfies("0.9.0", "1.0.0"));
	}

	/// Assertion: `PluginMessage::validate` accepts a message with non-empty
	/// id, sender, recipient and action.
	#[tokio::test]
	async fn test_plugin_message_validation() {
		assert!(
			PluginMessage::new(
				"sender".to_string(),
				"receiver".to_string(),
				"action".to_string(),
				serde_json::json!({}),
			)
			.validate()
			.is_ok()
		);
	}

	/// Assertion: `APIVersion` 1.0.0 is compatible with 1.1.0 and not 2.0.0.
	#[tokio::test]
	async fn test_api_version_compatibility() {
		let v1 = APIVersion { PreRelease: None, major: 1, minor: 0, patch: 0 };

		assert!(v1.IsCompatible(&APIVersion {
			major: 1,
			minor: 1,
			patch: 0,
			PreRelease: None
		}));

		assert!(!v1.IsCompatible(&APIVersion {
			major: 2,
			minor: 0,
			patch: 0,
			PreRelease: None
		}));
	}

	/// Assertion: default sandbox is enabled, caps memory at 128 MB, and denies
	/// network and filesystem.
	#[tokio::test]
	async fn test_sandbox_config_default() {
		let config = PluginSandboxConfig::default();

		assert!(config.enabled);

		assert_eq!(config.MaxMemoryMb, Some(128));

		assert!(!config.NetworkAllowed);

		assert!(!config.FilesystemAllowed);
	}

	/// Assertion: `ValidatePlugin` returns `Valid` for the fixture and its
	/// metadata matches the fixture values.
	#[tokio::test]
	async fn test_plugin_metadata_validation() {
		let manager = PluginManager::new("1.0.0".to_string());

		// Directly reference TestPlugin to avoid trait bound issues
		let result = manager.ValidatePlugin(&TestPlugin);

		assert!(matches!(result, PluginValidationResult::Valid));

		// Verify the TestPlugin metadata can be accessed
		let metadata = test_metadata();

		assert_eq!(metadata.id, "test");

		assert_eq!(metadata.name, "Test Plugin");

		assert_eq!(metadata.version, "1.0.0");

		assert_eq!(metadata.author, "Test");

		assert_eq!(metadata.description, "A test plugin");
	}

	/// Assertion: a sender may message a target only when its declared
	/// `InterPlugin` permission covers the target id and action, `*` acts as a
	/// wildcard, an unregistered sender or a sender without a grant is denied,
	/// and only delivered messages are recorded in `GetMessageQueue`.
	#[tokio::test]
	async fn test_inter_plugin_permission_enforced() {
		let manager = PluginManager::new("1.0.0".to_string());

		manager
			.register(peer(
				"sender",
				vec![PluginPermission::InterPlugin {
					plugins: vec!["receiver".to_string()],

					actions: vec!["ping".to_string()],
				}],
			))
			.await
			.unwrap();

		manager
			.register(peer(
				"stranger",
				vec![PluginPermission::Custom("telemetry".to_string())],
			))
			.await
			.unwrap();

		manager
			.register(peer(
				"wild",
				vec![PluginPermission::InterPlugin {
					plugins: vec!["*".to_string()],

					actions: vec!["*".to_string()],
				}],
			))
			.await
			.unwrap();

		manager.register(peer("receiver", vec![])).await.unwrap();

		manager.start("receiver").await.unwrap();

		let allowed = PluginMessage::new(
			"sender".to_string(),
			"receiver".to_string(),
			"ping".to_string(),
			serde_json::json!({"n":1}),
		);

		let reply = manager.SendMessage(allowed.clone()).await.unwrap();

		assert_eq!(reply.action, "reply");

		assert_eq!(reply.to, "sender");

		let queue = manager.GetMessageQueue().await;

		assert_eq!(queue.len(), 1);

		assert_eq!(queue[0].id, allowed.id);

		assert_eq!(queue[0].action, "ping");

		assert!(
			manager
				.SendMessage(PluginMessage::new(
					"sender".to_string(),
					"receiver".to_string(),
					"pong".to_string(),
					serde_json::json!({}),
				))
				.await
				.is_err()
		);

		assert!(
			manager
				.SendMessage(PluginMessage::new(
					"sender".to_string(),
					"sender".to_string(),
					"ping".to_string(),
					serde_json::json!({}),
				))
				.await
				.is_err()
		);

		assert!(
			manager
				.SendMessage(PluginMessage::new(
					"stranger".to_string(),
					"receiver".to_string(),
					"ping".to_string(),
					serde_json::json!({}),
				))
				.await
				.is_err()
		);

		assert!(
			manager
				.SendMessage(PluginMessage::new(
					"wild".to_string(),
					"receiver".to_string(),
					"anything".to_string(),
					serde_json::json!({}),
				))
				.await
				.is_ok()
		);

		let queue = manager.GetMessageQueue().await;

		assert_eq!(queue.len(), 2);

		assert_eq!(queue[1].action, "anything");
	}

	/// Assertion: `register` refuses malformed permissions and leaves the
	/// registry empty, while a well-formed permission set registers and
	/// validates.
	#[tokio::test]
	async fn test_register_rejects_invalid_permissions() {
		let manager = PluginManager::new("1.0.0".to_string());

		let invalid = vec![
			PluginPermission::Filesystem {
				read: false,

				write: false,

				paths: vec!["/tmp/work".to_string()],
			},
			PluginPermission::Filesystem {
				read: true,

				write: false,

				paths: vec![],
			},
			PluginPermission::Filesystem {
				read: true,

				write: false,

				paths: vec!["../escape".to_string()],
			},
			PluginPermission::Network {
				outbound: false,

				inbound: false,

				hosts: vec!["example.com".to_string()],
			},
			PluginPermission::Network {
				outbound: true,

				inbound: false,

				hosts: vec![],
			},
			PluginPermission::Network {
				outbound: true,

				inbound: false,

				hosts: vec!["bad host".to_string()],
			},
			PluginPermission::System { cpu: false, memory: false },
			PluginPermission::InterPlugin {
				plugins: vec![],

				actions: vec!["ping".to_string()],
			},
			PluginPermission::InterPlugin {
				plugins: vec!["receiver".to_string()],

				actions: vec![String::new()],
			},
			PluginPermission::Custom("   ".to_string()),
		];

		for bad in invalid {
			assert!(
				manager.register(peer("bad", vec![bad.clone()])).await.is_err(),
				"expected {bad:?} to be refused"
			);
		}

		assert!(manager.ListPlugins().await.unwrap().is_empty());

		assert!(
			manager
				.register(peer(
					"good",
					vec![
						PluginPermission::Filesystem {
							read: true,

							write: false,

							paths: vec!["/tmp/work".to_string()],
						},
						PluginPermission::Network {
							outbound: true,

							inbound: false,

							hosts: vec!["api.example.com".to_string()],
						},
						PluginPermission::System { cpu: true, memory: false },
						PluginPermission::InterPlugin {
							plugins: vec!["receiver".to_string()],

							actions: vec!["ping".to_string()],
						},
						PluginPermission::Custom("telemetry".to_string()),
					]
				))
				.await
				.is_ok()
		);

		let plugins = manager.ListPlugins().await.unwrap();

		assert_eq!(plugins.len(), 1);

		assert_eq!(plugins[0].id, "good");
	}

	/// Assertion: `ValidatePlugin` reports `Invalid` for a plugin whose
	/// declared permission is malformed and `Valid` for a well-formed one.
	#[tokio::test]
	async fn test_validate_plugin_checks_permissions() {
		let manager = PluginManager::new("1.0.0".to_string());

		let invalid = PeerPlugin {
			metadata: PluginMetadata {
				MaxAirVersion: None,

				MinAirVersion: "0.0.1".to_string(),

				author: "Test".to_string(),

				capabilities: vec![],

				dependencies: vec![],

				description: "Invalid permission fixture".to_string(),

				id: "invalid".to_string(),

				name: "Invalid".to_string(),

				version: "1.0.0".to_string(),
			},

			permissions: vec![PluginPermission::System {
				cpu: false,

				memory: false,
			}],

			sandbox: None,
		};

		assert!(matches!(
			manager.ValidatePlugin(&invalid),
			PluginValidationResult::Invalid(_)
		));

		assert!(matches!(
			manager.ValidatePlugin(&PeerPlugin {
				permissions: vec![PluginPermission::System {
					cpu: true,

					memory: false,
				}],

				..invalid
			}),
			PluginValidationResult::Valid
		));
	}

	/// Assertion: `CreateSandbox` accepts the default config, refuses every
	/// malformed limit without storing it, and `register` refuses a plugin
	/// whose sandbox config is malformed.
	#[tokio::test]
	async fn test_sandbox_config_validation() {
		let registry = PluginSandboxManager::new();

		assert!(
			registry
				.CreateSandbox("ok".to_string(), PluginSandboxConfig::default())
				.await
				.is_ok()
		);

		assert!(registry.IsSandboxed("ok").await);

		let invalid = vec![
			PluginSandboxConfig { MaxMemoryMb: Some(0), ..Default::default() },
			PluginSandboxConfig {
				MaxCPUPercent: Some(0.0),
				..Default::default()
			},
			PluginSandboxConfig {
				MaxCPUPercent: Some(100.1),
				..Default::default()
			},
			PluginSandboxConfig {
				MaxCPUPercent: Some(f64::NAN),
				..Default::default()
			},
			PluginSandboxConfig { TimeoutSecs: Some(0), ..Default::default() },
			PluginSandboxConfig {
				AllowedPaths: vec![String::new()],
				..Default::default()
			},
			PluginSandboxConfig {
				AllowedPaths: vec!["/tmp/../etc".to_string()],
				..Default::default()
			},
			PluginSandboxConfig {
				AllowedPaths: vec!["/tmp/work".to_string()],
				..Default::default()
			},
		];

		for bad in invalid {
			assert!(
				registry.CreateSandbox("bad".to_string(), bad).await.is_err(),
				"expected malformed sandbox config to be refused"
			);
		}

		assert!(registry.GetSandbox("bad").await.is_none());

		assert!(
			registry
				.CreateSandbox(String::new(), PluginSandboxConfig::default())
				.await
				.is_err()
		);

		let mut with_fs = PluginSandboxConfig::default();

		with_fs.FilesystemAllowed = true;

		with_fs.AllowedPaths = vec!["/tmp/work".to_string()];

		assert!(
			registry.CreateSandbox("fs".to_string(), with_fs).await.is_ok()
		);

		let manager = PluginManager::new("1.0.0".to_string());

		assert!(
			manager
				.register(peer_with_sandbox(
					"tiny",
					vec![],
					Some(PluginSandboxConfig {
						MaxMemoryMb: Some(0),
						..Default::default()
					})
				))
				.await
				.is_err()
		);

		assert!(manager.ListPlugins().await.unwrap().is_empty());
	}

	/// Assertion: `CheckAPIVersionCompatibility` accepts a missing or
	/// compatible `api:` capability and refuses an incompatible or malformed
	/// one.
	#[test]
	fn test_plugin_manager_api_version_check() {
		let manager = PluginManager::new("1.0.0".to_string());

		let mut metadata = test_metadata().clone();

		// No declared API version targets the current host API version.
		assert!(manager.CheckAPIVersionCompatibility(&metadata).is_ok());

		metadata.capabilities = vec!["api:1.1.0".to_string()];

		assert!(manager.CheckAPIVersionCompatibility(&metadata).is_ok());

		metadata.capabilities = vec!["api:2.0.0".to_string()];

		assert!(manager.CheckAPIVersionCompatibility(&metadata).is_err());

		metadata.capabilities = vec!["api:not-a-version".to_string()];

		assert!(manager.CheckAPIVersionCompatibility(&metadata).is_err());
	}

	/// Assertion: an absent optional dependency does not block registration,
	/// while a registered optional dependency must satisfy its version bounds.
	#[tokio::test]
	async fn test_optional_dependency_version_bounds_checked_when_present() {
		let dependent = || {
			PeerPlugin {
				metadata: PluginMetadata {
					MaxAirVersion: None,

					MinAirVersion: "0.0.1".to_string(),

					author: "Test".to_string(),

					capabilities: vec![],

					dependencies: vec![PluginDependency {
						PluginID: "opt".to_string(),

						MinVersion: "1.0.0".to_string(),

						MaxVersion: Some("2.0.0".to_string()),

						optional: true,
					}],

					description: "Optional dependency fixture".to_string(),

					id: "dependent".to_string(),

					name: "Dependent".to_string(),

					version: "1.0.0".to_string(),
				},

				permissions: vec![],

				sandbox: None,
			}
		};

		let opt = |version: &str| -> Arc<Box<dyn Plugin>> {
			Arc::new(Box::new(PeerPlugin {
				metadata: PluginMetadata {
					MaxAirVersion: None,

					MinAirVersion: "0.0.1".to_string(),

					author: "Test".to_string(),

					capabilities: vec![],

					dependencies: vec![],

					description: "Optional dependency".to_string(),

					id: "opt".to_string(),

					name: "Opt".to_string(),

					version: version.to_string(),
				},

				permissions: vec![],

				sandbox: None,
			}) as Box<dyn Plugin>)
		};

		// Absent optional dependency: registration succeeds.
		let absent = PluginManager::new("1.0.0".to_string());

		assert!(
			absent
				.register(Arc::new(Box::new(dependent()) as Box<dyn Plugin>))
				.await
				.is_ok()
		);

		// Registered optional dependency within [1.0.0, 2.0.0]: succeeds.
		let within = PluginManager::new("1.0.0".to_string());

		within.register(opt("2.0.0")).await.unwrap();

		assert!(
			within
				.register(Arc::new(Box::new(dependent()) as Box<dyn Plugin>))
				.await
				.is_ok()
		);

		// Registered optional dependency above MaxVersion: refused.
		let too_new = PluginManager::new("1.0.0".to_string());

		too_new.register(opt("3.0.0")).await.unwrap();

		assert!(
			too_new
				.register(Arc::new(Box::new(dependent()) as Box<dyn Plugin>))
				.await
				.is_err()
		);

		// Registered optional dependency below MinVersion: refused.
		let too_old = PluginManager::new("1.0.0".to_string());

		too_old.register(opt("0.9.0")).await.unwrap();

		assert!(
			too_old
				.register(Arc::new(Box::new(dependent()) as Box<dyn Plugin>))
				.await
				.is_err()
		);
	}

	/// Assertion: sandbox limit conversions map MB to bytes, percent to
	/// hundredths of a percent and seconds to `Duration`, with `None` staying
	/// unbounded and out-of-range values clamped or refused.
	#[test]
	fn test_sandbox_policy_limit_conversion() {
		use crate::Plugins::Runtime::PluginSandbox::Policy;

		assert_eq!(Policy::MemoryBytes::Fn(Some(128)), Some(128 * 1024 * 1024));

		assert_eq!(Policy::MemoryBytes::Fn(None), None);

		assert_eq!(Policy::MemoryBytes::Fn(Some(u64::MAX)), Some(usize::MAX));

		assert_eq!(Policy::CPURate::Fn(Some(10.0)), Some(1000));

		assert_eq!(Policy::CPURate::Fn(Some(100.0)), Some(10000));

		assert_eq!(Policy::CPURate::Fn(Some(0.001)), Some(1));

		assert_eq!(Policy::CPURate::Fn(Some(150.0)), Some(10000));

		assert_eq!(Policy::CPURate::Fn(None), None);

		assert_eq!(Policy::CPURate::Fn(Some(f64::NAN)), None);

		assert_eq!(Policy::CPURate::Fn(Some(0.0)), None);

		assert_eq!(Policy::CPURate::Fn(Some(-5.0)), None);

		assert_eq!(
			Policy::Timeout::Fn(Some(30)),
			Some(std::time::Duration::from_secs(30))
		);

		assert_eq!(Policy::Timeout::Fn(None), None);
	}

	/// Assertion: the Windows Job Object policy always sets kill-on-job-close
	/// and die-on-unhandled-exception, never sets breakaway flags, maps the
	/// default config to 128 MB per-process and job memory, a 1000 hundredths
	/// CPU rate cap and a 30 s timeout, leaves uncapped fields unset, and
	/// yields `None` when the sandbox is disabled.
	#[test]
	fn test_sandbox_windows_limits_policy() {
		use crate::Plugins::Runtime::PluginSandbox::Policy::WindowsLimits;

		let default = PluginSandboxConfig::default();

		let limits =
			WindowsLimits::Fn(&default).expect("default config is enabled");

		assert_eq!(
			limits.LimitFlags,
			WindowsLimits::JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE
				| WindowsLimits::JOB_OBJECT_LIMIT_DIE_ON_UNHANDLED_EXCEPTION
				| WindowsLimits::JOB_OBJECT_LIMIT_PROCESS_MEMORY
				| WindowsLimits::JOB_OBJECT_LIMIT_JOB_MEMORY
		);

		assert_eq!(
			limits.LimitFlags
				& (WindowsLimits::JOB_OBJECT_LIMIT_BREAKAWAY_OK
					| WindowsLimits::JOB_OBJECT_LIMIT_SILENT_BREAKAWAY_OK),
			0
		);

		assert_eq!(limits.ProcessMemoryLimit, 128 * 1024 * 1024);

		assert_eq!(limits.JobMemoryLimit, 128 * 1024 * 1024);

		assert_eq!(limits.CPURate, Some(1000));

		assert_eq!(limits.Timeout, Some(std::time::Duration::from_secs(30)));

		let uncapped = PluginSandboxConfig {
			MaxMemoryMb: None,

			MaxCPUPercent: None,

			TimeoutSecs: None,

			..Default::default()
		};

		let limits = WindowsLimits::Fn(&uncapped).unwrap();

		assert_eq!(
			limits.LimitFlags,
			WindowsLimits::JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE
				| WindowsLimits::JOB_OBJECT_LIMIT_DIE_ON_UNHANDLED_EXCEPTION
		);

		assert_eq!(limits.ProcessMemoryLimit, 0);

		assert_eq!(limits.JobMemoryLimit, 0);

		assert_eq!(limits.CPURate, None);

		assert_eq!(limits.Timeout, None);

		assert_eq!(
			WindowsLimits::Fn(&PluginSandboxConfig {
				enabled: false,
				..Default::default()
			}),
			None
		);
	}

	/// Assertion: the macOS `sandbox-exec` profile denies by default, omits
	/// network rules unless `NetworkAllowed`, keeps filesystem writes denied
	/// unless `FilesystemAllowed` (with `AllowedPaths` limiting subpaths and
	/// an empty list allowing everything), escapes quotes and backslashes,
	/// refuses control characters, and is `None` when disabled.
	#[test]
	fn test_sandbox_macos_profile_policy() {
		use crate::Plugins::Runtime::PluginSandbox::Policy::MacosProfile;

		let default = PluginSandboxConfig::default();

		let profile = MacosProfile::Fn("/opt/plugins/demo/main", &default)
			.unwrap()
			.expect("default config is enabled");

		assert!(profile.starts_with("(version 1)\n(deny default)"));

		assert!(profile.contains(
			"(allow process-exec (literal \"/opt/plugins/demo/main\"))"
		));

		assert!(profile.contains("(subpath \"/usr/lib\")"));

		assert!(!profile.contains("(allow network"));

		assert!(!profile.contains("(allow file-read*)"));

		assert!(!profile.contains("(allow file-write*)"));

		assert!(
			profile.contains("(allow file-write* (literal \"/dev/null\"))")
		);

		assert!(
			MacosProfile::Fn(
				"/opt/plugins/demo/main",
				&PluginSandboxConfig {
					NetworkAllowed: true,
					..Default::default()
				}
			)
			.unwrap()
			.unwrap()
			.contains("(allow network*)")
		);

		let scoped = PluginSandboxConfig {
			FilesystemAllowed: true,

			AllowedPaths: vec!["/tmp/work".to_string()],

			..Default::default()
		};

		let profile = MacosProfile::Fn("/opt/plugins/demo/main", &scoped)
			.unwrap()
			.unwrap();

		assert!(profile.contains("(allow file-read* "));

		assert!(profile.contains("(subpath \"/tmp/work\")"));

		assert!(profile.contains("(allow file-write* "));

		assert!(!profile.contains("(allow file-read*)"));

		assert!(!profile.contains("(allow file-write*)"));

		let unrestricted = PluginSandboxConfig {
			FilesystemAllowed: true,
			..Default::default()
		};

		let profile = MacosProfile::Fn("/opt/plugins/demo/main", &unrestricted)
			.unwrap()
			.unwrap();

		assert!(profile.contains("(allow file-read*)"));

		assert!(profile.contains("(allow file-write*)"));

		assert!(
			MacosProfile::Fn(
				"/opt/plugins/demo/main",
				&PluginSandboxConfig {
					FilesystemAllowed: true,

					AllowedPaths: vec!["/tmp/a\"b\\c".to_string()],

					..Default::default()
				}
			)
			.unwrap()
			.unwrap()
			.contains("(subpath \"/tmp/a\\\"b\\\\c\")")
		);

		assert!(
			MacosProfile::Fn(
				"/opt/plugins/demo/main",
				&PluginSandboxConfig {
					FilesystemAllowed: true,

					AllowedPaths: vec!["/tmp/a\nb".to_string()],

					..Default::default()
				}
			)
			.is_err()
		);

		assert!(
			MacosProfile::Fn(
				"/opt/plugins/demo/main",
				&PluginSandboxConfig { enabled: false, ..Default::default() }
			)
			.unwrap()
			.is_none()
		);
	}

	use std::sync::Arc;

	use async_trait::async_trait;

	use crate::Plugins::{
		Contract::{
			Plugin::ContractPlugin as Plugin,
			PluginDependency::ContractPluginDependency as PluginDependency,
			PluginHooks::ContractPluginHooks as PluginHooks,
			PluginMetadata::ContractPluginMetadata as PluginMetadata,
			PluginPermission::ContractPluginPermission as PluginPermission,
		},
		Model::{
			PluginMessage::ModelPluginMessage as PluginMessage,
			PluginState::ModelPluginState as PluginState,
			PluginValidationResult::ModelPluginValidationResult as PluginValidationResult,
		},
		Runtime::{
			APIVersion::APIVersion::APIVersionAPIVersion as APIVersion,
			PluginManager::RuntimePluginManager as PluginManager,
			PluginSandboxConfig::PluginSandboxConfiguration as PluginSandboxConfig,
			PluginSandboxManager::RuntimePluginSandboxManager as PluginSandboxManager,
		},
	};
}
