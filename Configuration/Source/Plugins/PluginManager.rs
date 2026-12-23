//! # LibraryAir::Plugins::PluginManager: plugin lifecycle authority
//!
//! ## Contract
//!
//! - `PluginManager { plugins, MessageQueue, AirVersion, EnableSandbox,
//!   StartupTimeout, OperationTimeout }`: registry of registered plugins behind
//!   `Arc<BBTreeMap<..>>`, a message queue, the host Air version, the sandbox
//!   flag and two timeouts (defaults: 30 s startup, 60 s operation).
//! - `register(<Plugin>) -> Result<()>`: validates metadata, Air version, API
//!   version and dependencies, awaits `OnLoad` under `StartupTimeout`, and
//!   stores the plugin as `Loaded`.
//! - `start(<ID>) -> Result<()>`, `stop(<ID>) -> Result<()>`, `load(<ID>) ->
//!   Result<()>` and `unload(<ID>) -> Result<()>`: transition a registered
//!   plugin and await the matching hook; `unload` removes the entry before
//!   `OnUnload`.
//! - `SendMessage(<Message>) -> Result<PluginMessage>`: validates the message,
//!   requires both endpoints to exist and the target to be `Running`, consults
//!   `CheckInterPluginPermission`, and awaits the target's `Message` under
//!   `OperationTimeout`.
//! - `ValidatePluginMetadata`, `CheckAirVersionCompatibility`,
//!   `CheckAPIVersionCompatibility`, `CheckDependencies` and `ValidatePlugin`
//!   report the checks they name; `VersionSatisfies(<Actual>, <Required>) ->
//!   bool` compares dot-separated components.
//! - `CheckAPIVersionCompatibility(<Metadata>) -> Result<()>`: reads the
//!   plugin's target API version from an `api:<major.minor.patch>` entry in
//!   `capabilities` (default `APIVersion::current()`), parses it with
//!   `APIVersion::parse` and accepts it when `APIVersionManager::IsCompatible`
//!   holds against the host API version; refuses an unparsable or incompatible
//!   version with `AirError::Plugin` (mechanism: `Result`).
//! - Refuses a plugin with an empty or over-long id, empty name, version or
//!   author, an unsatisfied `MinAirVersion` or exceeded `MaxAirVersion`, a
//!   missing non-optional dependency, a dependency below `MinVersion`, above
//!   `MaxVersion` or in a state other than `Running`/`Loaded`, or an `OnLoad`
//!   error or timeout, when `register` returns `AirError::Plugin` (mechanism:
//!   `Result`).
//! - Refuses an unknown plugin id in `start`, `stop`, `load`, `unload`,
//!   `SendMessage`, `GetPluginState` and `GetPluginPermissions`, and returns
//!   hook errors and timeouts as `AirError` (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Permissions are not enforced: `ValidateCapabilitiesAndPermissions` only
//!   logs warnings and returns `Ok(())`, and `CheckInterPluginPermission`
//!   always returns `true`.
//! - The sandbox flag is not enforced: `EnableSandbox` selects the stored
//!   `SandboxConfig` and a log line; no isolation is applied. Every
//!   `PluginSandboxConfig` field (`MaxMemoryMb`, `MaxCPUPercent`,
//!   `NetworkAllowed`, `FilesystemAllowed`, `AllowedPaths`, `TimeoutSecs`) is
//!   advisory: `register` logs a warning that the limits are not enforced, and
//!   `start` logs that it starts with an advisory sandbox config. A real
//!   sandbox would need OS-specific primitives (Job Objects on Windows,
//!   seccomp/cgroups on Linux, `sandbox-exec` on macOS), which this crate does
//!   not link.
//! - A spawned plugin child is monitored only through `LoadedPlugin::GetState`
//!   (`running`, `lastExit`, captured `output` tail) and the next
//!   `OnStart`/`OnLoad`; the manager has no background watcher, so a crashed
//!   child leaves the registry state `Running` until one of those calls
//!   observes the exit.
//! - `DiscoverPlugins` delegates to `PluginLoader::DiscoverInPath` and
//!   `LoadFromManifest` parses the manifest and returns its plugin id.
//! - A plugin declares its API version only through an `api:<version>`
//!   capability entry; there is no dedicated metadata field, so a plugin with
//!   no such entry is assumed to target `APIVersion::current()`.
//!   `APIVersion::IsCompatible` ignores patch and pre-release, so the check
//!   decides on major and minor alone.
//! - `StartAll` and `StopAll` log per-plugin failures and always return
//!   `Ok(())`; `StopAll` reverses the map scan order, not a dependency order.
//! - `ValidatePlugin` checks metadata, Air version and API version
//!   compatibility, not dependencies or capabilities.
//! - `VersionSatisfies` skips non-numeric components and returns `true` when
//!   every compared component is equal or unparsable.
//! - `CheckDependencies` skips optional dependencies, so their `MinVersion` and
//!   `MaxVersion` are not checked.
//! - `MessageQueue` is stored and never read or written.

use std::{sync::Arc, time::Duration};

use bbtree::BBTreeMap;
use chrono::Utc;
use serde::{Deserialize, Serialize};
use tokio::sync::RwLock;

use crate::{
	AirError,
	Plugins::{
		APIVersion::{APIVersion, APIVersionManager},
		Plugin::Trait as Plugin,
		PluginInfo::Struct as PluginInfo,
		PluginLoader::PluginLoader,
		PluginManifest::Struct as PluginManifest,
		PluginMessage::PluginMessage,
		PluginMetadata::Struct as PluginMetadata,
		PluginPermission::Enum as PluginPermission,
		PluginRegistry::Struct as PluginRegistry,
		PluginSandboxConfig::PluginSandboxConfig,
		PluginState::Enum as PluginState,
		PluginValidationResult::Enum as PluginValidationResult,
	},
	Result,
	dev_log,
};

/// Main plugin manager: registry, lifecycle transitions, validation and
/// message routing.
pub struct PluginManager {
	/// Registered plugins keyed by plugin id.
	plugins:Arc<BBTreeMap<String, PluginRegistry>>,

	/// Message queue; stored but never read or written.
	MessageQueue:Arc<RwLock<Vec<PluginMessage>>>,

	/// Host Air version used by `CheckAirVersionCompatibility`.
	AirVersion:String,

	/// Whether `register` keeps the plugin's sandbox configuration.
	EnableSandbox:bool,

	/// Timeout for `OnLoad` and `OnStart`.
	StartupTimeout:Duration,

	/// Timeout for `OnStop`, `OnUnload` and `Message`.
	OperationTimeout:Duration,
}

impl PluginManager {
	/// Create a manager for `AirVersion` with sandbox enabled and timeouts of
	/// 30 s startup and 60 s operation.
	pub fn new(AirVersion:String) -> Self {
		Self {
			AirVersion,

			EnableSandbox:true,

			MessageQueue:Arc::new(RwLock::new(Vec::new())),

			OperationTimeout:Duration::from_secs(60),

			StartupTimeout:Duration::from_secs(30),

			plugins:Arc::new(BBTreeMap::new()),
		}
	}

	/// Create a manager for `AirVersion` with the given sandbox flag and
	/// startup and operation timeouts in seconds.
	pub fn WithConfig(
		AirVersion:String,

		EnableSandbox:bool,

		StartupTimeoutSecs:u64,

		OperationTimeoutSecs:u64,
	) -> Self {
		Self {
			AirVersion,

			EnableSandbox,

			MessageQueue:Arc::new(RwLock::new(Vec::new())),

			OperationTimeout:Duration::from_secs(OperationTimeoutSecs),

			StartupTimeout:Duration::from_secs(StartupTimeoutSecs),

			plugins:Arc::new(BBTreeMap::new()),
		}
	}

	/// Enable or disable sandbox mode
	pub fn SetSandboxEnabled(&mut self, enabled:bool) {
		self.EnableSandbox = enabled;
	}

	/// Discover plugins in `directory` through `PluginLoader::DiscoverInPath`
	/// and return their plugin ids.
	pub async fn DiscoverPlugins(&self, directory:&str) -> Result<Vec<String>> {
		dev_log!(
			"extensions",
			"[PluginManager] Discovering plugins in directory: {}",
			directory
		);

		let Loader = PluginLoader::new();

		let Discovered = Loader.DiscoverInPath(directory).await?;

		Ok(Discovered.into_iter().map(|Each| Each.plugin_id).collect())
	}

	/// Read the plugin manifest at `path` and return its plugin id; refuses an
	/// unreadable file, an invalid manifest or an empty id.
	pub async fn LoadFromManifest(&self, path:&str) -> Result<String> {
		dev_log!(
			"extensions",
			"[PluginManager] Loading plugin from manifest: {}",
			path
		);

		let Text = tokio::fs::read_to_string(path).await.map_err(|e| {
			AirError::FileSystem(format!(
				"Failed to read plugin manifest {}: {}",
				path, e
			))
		})?;

		let Manifest =
			serde_json::from_str::<PluginManifest>(&Text).map_err(|e| {
				AirError::Serialization(format!(
					"Invalid plugin manifest {}: {}",
					path, e
				))
			})?;

		let plugin_id = Manifest.plugin.id.clone();

		if plugin_id.is_empty() {
			return Err(AirError::Plugin(format!(
				"Plugin manifest {} has an empty id",
				path
			)));
		}

		Ok(plugin_id)
	}

	/// Register a plugin: validate metadata, Air version, API version and
	/// dependencies, await `OnLoad` under `StartupTimeout`, and store it as
	/// `Loaded`.
	///
	/// # Errors
	///
	/// Returns `AirError::Plugin` when a check fails, or the hook's own error
	/// when `OnLoad` fails or times out.
	pub async fn register(&self, plugin:Arc<Box<dyn Plugin>>) -> Result<()> {
		let metadata = plugin.metadata();

		dev_log!(
			"extensions",
			"[PluginManager] Registering plugin: {} v{}",
			metadata.name,
			metadata.version
		);

		// Validate plugin metadata
		self.ValidatePluginMetadata(metadata)?;

		// Check Air version compatibility
		self.CheckAirVersionCompatibility(metadata)?;

		// Check API version compatibility
		self.CheckAPIVersionCompatibility(metadata)?;

		// Check dependencies
		self.CheckDependencies(metadata).await?;

		// Validate plugin capabilities and permissions
		self.ValidateCapabilitiesAndPermissions(plugin.as_ref().as_ref())?;

		// Setup sandbox configuration
		let sandbox = if self.EnableSandbox {
			plugin.SandboxConfig()
		} else {
			PluginSandboxConfig { enabled:false, ..Default::default() }
		};

		if sandbox.enabled {
			dev_log!(
				"extensions",
				"warn: [PluginManager] Plugin {} has an advisory sandbox \
				 config (enabled): Air applies no OS-level \
				 memory/CPU/network/filesystem/timeout isolation",
				metadata.id
			);
		}

		// Load plugin with timeout
		let LoadResult =
			tokio::time::timeout(self.StartupTimeout, plugin.OnLoad()).await;

		let _load_result = LoadResult
			.map_err(|_| {
				AirError::Plugin(format!(
					"Plugin {} load timeout after {:?}",
					metadata.name, self.StartupTimeout
				))
			})?
			.map_err(|e| {
				dev_log!(
					"extensions",
					"error: [PluginManager] Failed to load plugin {}: {}",
					metadata.name,
					e
				);

				e
			})?;

		// Register in map
		let _ = self.plugins.insert(
			metadata.id.clone(),
			PluginRegistry {
				LoadedAt:Some(Utc::now()),
				StartedAt:None,
				error:None,
				plugin:plugin.clone(),
				sandbox,
				state:PluginState::Loaded,
			},
		);

		dev_log!(
			"extensions",
			"[PluginManager] Plugin registered: {}",
			metadata.name
		);

		Ok(())
	}

	/// Refuse an empty id, an id over 100 bytes or with characters outside
	/// alphanumeric, `-` and `_`, and an empty name, version or author.
	///
	/// # Errors
	///
	/// Returns `AirError::Plugin` for the first failed check.
	pub fn ValidatePluginMetadata(
		&self,

		metadata:&PluginMetadata,
	) -> Result<()> {
		if metadata.id.is_empty() {
			return Err(crate::AirError::Plugin(
				"Plugin ID cannot be empty".to_string(),
			));
		}

		if metadata.id.len() > 100 {
			return Err(crate::AirError::Plugin(
				"Plugin ID too long (max 100 characters)".to_string(),
			));
		}

		if !metadata
			.id
			.chars()
			.all(|c| c.is_alphanumeric() || c == '-' || c == '_')
		{
			return Err(crate::AirError::Plugin(
				"Plugin ID contains invalid characters".to_string(),
			));
		}

		if metadata.name.is_empty() {
			return Err(crate::AirError::Plugin(
				"Plugin name cannot be empty".to_string(),
			));
		}

		if metadata.version.is_empty() {
			return Err(crate::AirError::Plugin(
				"Plugin version cannot be empty".to_string(),
			));
		}

		if metadata.author.is_empty() {
			return Err(crate::AirError::Plugin(
				"Plugin author cannot be empty".to_string(),
			));
		}

		Ok(())
	}

	/// Log a warning for each write-filesystem or network permission
	/// requested; nothing is denied.
	///
	/// Always returns `Ok(())`.
	pub fn ValidateCapabilitiesAndPermissions(
		&self,

		plugin:&dyn Plugin,
	) -> Result<()> {
		let permissions = plugin.permissions();

		// Warn on write-filesystem and network requests; nothing is denied.
		for permission in &permissions {
			match permission {
				PluginPermission::Filesystem { write, .. } if *write => {
					dev_log!(
						"extensions",
						"warn: [PluginManager] Plugin {} requests filesystem \
						 write access",
						plugin.metadata().id
					);
				},

				PluginPermission::Network { .. } => {
					dev_log!(
						"extensions",
						"warn: [PluginManager] Plugin {} requests network \
						 access",
						plugin.metadata().id
					);
				},

				_ => {},
			}
		}

		Ok(())
	}

	/// Refuse when `VersionSatisfies(AirVersion, MinAirVersion)` is false, or
	/// when `MaxAirVersion` is set and does not satisfy `AirVersion`.
	///
	/// # Errors
	///
	/// Returns `AirError::Plugin` naming the required and current versions.
	pub fn CheckAirVersionCompatibility(
		&self,

		metadata:&PluginMetadata,
	) -> Result<()> {
		A!(Guard(
			self.VersionSatisfies(&self.AirVersion, &metadata.MinAirVersion),
			AirError::Plugin(format!(
				"Plugin requires Air version {} or higher, current: {}",
				metadata.MinAirVersion, self.AirVersion
			))
		));

		match &metadata.MaxAirVersion {
			Some(max_version) => {
				A!(Guard(
					self.VersionSatisfies(max_version, &self.AirVersion),
					AirError::Plugin(format!(
						"Plugin is incompatible with Air version {}, max \
						 supported: {}",
						self.AirVersion, max_version
					))
				));
			},

			None => {},
		}

		Ok(())
	}

	/// Refuse a plugin whose declared API version is not compatible with the
	/// host API version.
	///
	/// The target API version comes from an `api:<major.minor.patch>` entry in
	/// `Metadata.capabilities`; a plugin that declares none is treated as
	/// targeting `APIVersion::current()`. The declared version is parsed with
	/// `APIVersion::parse` and compared with `APIVersionManager::IsCompatible`
	/// against the host API version.
	///
	/// # Errors
	///
	/// Returns `AirError::Plugin` when the declared version cannot be parsed
	/// or is not compatible with the host API version.
	pub fn CheckAPIVersionCompatibility(
		&self,

		Metadata:&PluginMetadata,
	) -> Result<()> {
		let PluginAPI = match Metadata
			.capabilities
			.iter()
			.find_map(|Capability| Capability.strip_prefix("api:"))
		{
			Some(Version) => {
				APIVersion::parse(Version).map_err(|e| {
					AirError::Plugin(format!(
						"Plugin {} declares an invalid API version \
						 '{}': {}",
						Metadata.id, Version, e
					))
				})?
			},

			None => APIVersion::current(),
		};

		let HostAPI = APIVersionManager::new();

		if !HostAPI.IsCompatible(&PluginAPI) {
			let Current = HostAPI.current();

			return Err(AirError::Plugin(format!(
				"Plugin {} targets API version {}.{}.{}, incompatible with \
				 host API {}.{}.{}",
				Metadata.id,
				PluginAPI.major,
				PluginAPI.minor,
				PluginAPI.patch,
				Current.major,
				Current.minor,
				Current.patch
			)));
		}

		Ok(())
	}

	/// Refuse a missing non-optional dependency, a version below
	/// `MinVersion` or above `MaxVersion`, or a dependency whose state is
	/// neither `Running` nor `Loaded`; `optional` dependencies are skipped.
	///
	/// # Errors
	///
	/// Returns `AirError::Plugin` for the first failing dependency.
	pub async fn CheckDependencies(
		&self,

		metadata:&PluginMetadata,
	) -> Result<()> {
		for dep in &metadata.dependencies {
			if !dep.optional {
				let DepPlugin = self
					.plugins
					.read(&dep.PluginID, |_, registry| {
						(
							registry.plugin.metadata().version.clone(),
							registry.state,
						)
					})
					.ok_or_else(|| {
						AirError::Plugin(format!(
							"Required dependency not found: {}",
							dep.PluginID
						))
					})?;

				let DepVersion = &DepPlugin.0;

				A!(Guard(
					self.VersionSatisfies(DepVersion, &dep.MinVersion),
					AirError::Plugin(format!(
						"Dependency {} version {} does not satisfy \
						 requirement {}",
						dep.PluginID, DepVersion, dep.MinVersion
					))
				));

				match &dep.MaxVersion {
					Some(MaxVersion) => {
						A!(Guard(
							self.VersionSatisfies(MaxVersion, DepVersion),
							AirError::Plugin(format!(
								"Dependency {} version {} exceeds maximum \
								 requirement {}",
								dep.PluginID, DepVersion, MaxVersion
							))
						));
					},

					None => {},
				}

				if DepPlugin.1 != PluginState::Running
					&& DepPlugin.1 != PluginState::Loaded
				{
					return Err(AirError::Plugin(format!(
						"Dependency {} is not ready (state: {:?})",
						dep.PluginID, DepPlugin.1
					)));
				}
			}
		}

		Ok(())
	}

	/// Start a plugin: no-op when already `Running`; otherwise set `Starting`,
	/// await `OnStart` under `StartupTimeout`, and set `Running` with
	/// `StartedAt` on success or `Error` with the message on failure.
	///
	/// # Errors
	///
	/// Returns `AirError::Plugin` for an unknown id or a timeout, or the
	/// hook's own error when `OnStart` fails.
	pub async fn start(&self, PluginID:&str) -> Result<()> {
		let (CurrentState, SandboxEnabled, plugin) = self
			.plugins
			.read(PluginID, |_, registry| {
				(
					registry.state,
					registry.sandbox.enabled,
					registry.plugin.clone(),
				)
			})
			.ok_or_else(|| {
				AirError::Plugin(format!("Plugin not found: {}", PluginID))
			})?;

		if CurrentState == PluginState::Running {
			dev_log!(
				"extensions",
				"[PluginManager] Plugin {} already running",
				PluginID
			);

			return Ok(());
		}

		self.plugins.update(PluginID, |_, registry| {
			registry.state = PluginState::Starting;
		});

		// Log the advisory sandbox mode; no isolation is applied.
		if self.EnableSandbox && SandboxEnabled {
			dev_log!(
				"extensions",
				"[PluginManager] Starting plugin {} with advisory sandbox \
				 config (no OS-level isolation is applied)",
				PluginID
			);
		}

		match tokio::time::timeout(self.StartupTimeout, plugin.OnStart()).await
		{
			Ok(Ok(())) => {
				self.plugins.update(PluginID, |_, registry| {
					registry.state = PluginState::Running;

					registry.StartedAt = Some(Utc::now());

					registry.error = None;
				});

				dev_log!(
					"extensions",
					"[PluginManager] Plugin started: {}",
					PluginID
				);

				Ok(())
			},

			Ok(Err(e)) => {
				self.plugins.update(PluginID, |_, registry| {
					registry.state = PluginState::Error;

					registry.error = Some(e.to_string());
				});

				dev_log!(
					"extensions",
					"error: [PluginManager] Plugin start failed: {}: {}",
					PluginID,
					e
				);

				Err(e)
			},

			Err(_) => {
				self.plugins.update(PluginID, |_, registry| {
					registry.state = PluginState::Error;

					registry.error = Some(format!(
						"Startup timeout after {:?}",
						self.StartupTimeout
					));
				});

				dev_log!(
					"extensions",
					"error: [PluginManager] Plugin start timeout: {}",
					PluginID
				);

				Err(AirError::Plugin(format!(
					"Plugin {} startup timeout",
					PluginID
				)))
			},
		}
	}

	/// Stop a plugin: no-op unless `Running`; otherwise set `Stopping`, await
	/// `OnStop` under `OperationTimeout`, and set `Loaded` with `StartedAt`
	/// cleared on success or `Error` with the message on failure.
	///
	/// # Errors
	///
	/// Returns `AirError::Plugin` for an unknown id or a timeout, or the
	/// hook's own error when `OnStop` fails.
	pub async fn stop(&self, PluginID:&str) -> Result<()> {
		let (CurrentState, plugin) = self
			.plugins
			.read(PluginID, |_, registry| {
				(registry.state, registry.plugin.clone())
			})
			.ok_or_else(|| {
				AirError::Plugin(format!("Plugin not found: {}", PluginID))
			})?;

		if CurrentState != PluginState::Running {
			dev_log!(
				"extensions",
				"[PluginManager] Plugin {} not running",
				PluginID
			);

			return Ok(());
		}

		self.plugins.update(PluginID, |_, registry| {
			registry.state = PluginState::Stopping;
		});

		match tokio::time::timeout(self.OperationTimeout, plugin.OnStop()).await
		{
			Ok(Ok(())) => {
				self.plugins.update(PluginID, |_, registry| {
					registry.state = PluginState::Loaded;

					registry.StartedAt = None;
				});

				dev_log!(
					"extensions",
					"[PluginManager] Plugin stopped: {}",
					PluginID
				);

				Ok(())
			},

			Ok(Err(e)) => {
				self.plugins.update(PluginID, |_, registry| {
					registry.state = PluginState::Error;

					registry.error = Some(e.to_string());
				});

				dev_log!(
					"extensions",
					"error: [PluginManager] Plugin stop failed: {}: {}",
					PluginID,
					e
				);

				Err(e)
			},

			Err(_) => {
				self.plugins.update(PluginID, |_, registry| {
					registry.state = PluginState::Error;

					registry.error = Some(format!(
						"Stop timeout after {:?}",
						self.OperationTimeout
					));
				});

				dev_log!(
					"extensions",
					"error: [PluginManager] Plugin stop timeout: {}",
					PluginID
				);

				Err(AirError::Plugin(format!(
					"Plugin {} stop timeout",
					PluginID
				)))
			},
		}
	}

	/// Start every registered plugin in map scan order; per-plugin failures
	/// are logged and `Ok(())` is always returned.
	pub async fn StartAll(&self) -> Result<()> {
		let mut PluginIDs:Vec<String> = Vec::new();

		let _ = self.plugins.scan::<String, ()>(.., |ID, _| {
			PluginIDs.push(ID.clone());

			std::ops::ControlFlow::Continue(())
		});

		dev_log!(
			"extensions",
			"[PluginManager] Starting {} plugins",
			PluginIDs.len()
		);

		for PluginID in PluginIDs {
			match self.start(&PluginID).await {
				Err(e) => {
					dev_log!(
						"extensions",
						"warn: [PluginManager] Failed to start plugin {}: {}",
						PluginID,
						e
					);
				},

				Ok(_) => {},
			}
		}

		Ok(())
	}

	/// Stop every registered plugin in reverse map scan order; per-plugin
	/// failures are logged and `Ok(())` is always returned.
	pub async fn StopAll(&self) -> Result<()> {
		let mut PluginIDs:Vec<String> = Vec::new();

		let _ = self.plugins.scan::<String, ()>(.., |ID, _| {
			PluginIDs.push(ID.clone());

			std::ops::ControlFlow::Continue(())
		});

		dev_log!(
			"extensions",
			"[PluginManager] Stopping {} plugins",
			PluginIDs.len()
		);

		// Reverse scan order; this is not a dependency order.
		for plugin_id in PluginIDs.into_iter().rev() {
			match self.stop(&plugin_id).await {
				Err(e) => {
					dev_log!(
						"extensions",
						"warn: [PluginManager] Failed to stop plugin {}: {}",
						plugin_id,
						e
					);
				},

				Ok(_) => {},
			}
		}

		Ok(())
	}

	/// Load a plugin: no-op unless the state is `Unloaded`; otherwise await
	/// `OnLoad` under `StartupTimeout` and set `Loaded` with `LoadedAt`, or
	/// `Error` with the message on failure.
	///
	/// # Errors
	///
	/// Returns `AirError::Plugin` for an unknown id or a timeout, or the
	/// hook's own error when `OnLoad` fails.
	pub async fn load(&self, plugin_id:&str) -> Result<()> {
		let (CurrentState, plugin) = self
			.plugins
			.read(plugin_id, |_, registry| {
				(registry.state, registry.plugin.clone())
			})
			.ok_or_else(|| {
				AirError::Plugin(format!("Plugin not found: {}", plugin_id))
			})?;

		if CurrentState != PluginState::Unloaded {
			dev_log!(
				"extensions",
				"[PluginManager] Plugin {} already loaded",
				plugin_id
			);

			return Ok(());
		}

		match tokio::time::timeout(self.StartupTimeout, plugin.OnLoad()).await {
			Ok(Ok(())) => {
				self.plugins.update(plugin_id, |_, registry| {
					registry.state = PluginState::Loaded;

					registry.LoadedAt = Some(Utc::now());

					registry.error = None;
				});

				dev_log!(
					"extensions",
					"[PluginManager] Plugin loaded: {}",
					plugin_id
				);

				Ok(())
			},

			Ok(Err(e)) => {
				self.plugins.update(plugin_id, |_, registry| {
					registry.state = PluginState::Error;

					registry.error = Some(e.to_string());
				});

				dev_log!(
					"extensions",
					"error: [PluginManager] Plugin load failed: {}: {}",
					plugin_id,
					e
				);

				Err(e)
			},

			Err(_) => {
				self.plugins.update(plugin_id, |_, registry| {
					registry.state = PluginState::Error;

					registry.error = Some(format!(
						"Load timeout after {:?}",
						self.StartupTimeout
					));
				});

				dev_log!(
					"extensions",
					"error: [PluginManager] Plugin load timeout: {}",
					plugin_id
				);

				Err(AirError::Plugin(format!(
					"Plugin {} load timeout",
					plugin_id
				)))
			},
		}
	}

	/// Stop the plugin, remove it from the registry, then await `OnUnload`
	/// under `OperationTimeout`; the entry stays removed even when the hook
	/// fails or times out.
	///
	/// # Errors
	///
	/// Returns `AirError::Plugin` for an unknown id or a timeout, the error
	/// from `stop`, or the hook's own error when `OnUnload` fails.
	pub async fn unload(&self, plugin_id:&str) -> Result<()> {
		// First stop the plugin
		self.stop(plugin_id).await?;

		let plugin = self
			.plugins
			.read(plugin_id, |_, registry| registry.plugin.clone())
			.ok_or_else(|| {
				AirError::Plugin(format!("Plugin not found: {}", plugin_id))
			})?;

		self.plugins.remove(plugin_id);

		match tokio::time::timeout(self.OperationTimeout, plugin.OnUnload())
			.await
		{
			Ok(Ok(())) => {
				dev_log!(
					"extensions",
					"[PluginManager] Plugin unloaded: {}",
					plugin_id
				);

				Ok(())
			},

			Ok(Err(e)) => {
				// Plugin is removed from registry even if unload fails
				dev_log!(
					"extensions",
					"error: [PluginManager] Plugin unload error: {}: {}",
					plugin_id,
					e
				);

				Err(e)
			},

			Err(_) => {
				// Plugin is removed from registry even if timeout occurs
				dev_log!(
					"extensions",
					"warn: [PluginManager] Plugin unload timeout: {}",
					plugin_id
				);

				Err(AirError::Plugin(format!(
					"Plugin {} unload timeout",
					plugin_id
				)))
			},
		}
	}

	/// Validate `message`, require the sender and a `Running` target to be
	/// registered, consult `CheckInterPluginPermission`, and await the
	/// target's `Message` under `OperationTimeout`.
	///
	/// # Errors
	///
	/// Returns `AirError::Plugin` when validation fails, an endpoint is
	/// missing, the target is not `Running`, permission is denied, or the
	/// send times out; returns the target's own error otherwise.
	pub async fn SendMessage(
		&self,

		message:PluginMessage,
	) -> Result<PluginMessage> {
		// Validate message
		message.validate()?;

		let (TargetState, plugin, TargetMetadata) = self
			.plugins
			.read(&message.to, |_, registry| {
				(
					registry.state,
					registry.plugin.clone(),
					registry.plugin.metadata().clone(),
				)
			})
			.ok_or_else(|| {
				AirError::Plugin(format!(
					"Target plugin not found: {}",
					message.to
				))
			})?;

		if TargetState != PluginState::Running {
			return Err(AirError::Plugin(format!(
				"Target plugin not running: {} (state: {:?})",
				message.to, TargetState
			)));
		}

		// Permission hook; currently always allows.
		let SenderMetadata = self
			.plugins
			.read(&message.from, |_, registry| {
				registry.plugin.metadata().clone()
			})
			.ok_or_else(|| {
				AirError::Plugin(format!(
					"Sender plugin not found: {}",
					message.from
				))
			})?;

		if !self.CheckInterPluginPermission(
			&SenderMetadata,
			&TargetMetadata,
			&message,
		) {
			return Err(AirError::Plugin(format!(
				"Permission denied: {} cannot send to {}",
				message.from, message.to
			)));
		}

		// Send message with timeout
		let SendResult = tokio::time::timeout(
			self.OperationTimeout,
			plugin.Message(&message.from, &message),
		)
		.await;

		SendResult.map_err(|_| {
			AirError::Plugin(format!(
				"Message send timeout: {} -> {}",
				message.from, message.to
			))
		})?
	}

	/// Always returns `true`; no inter-plugin permission is checked.
	fn CheckInterPluginPermission(
		&self,

		_sender:&PluginMetadata,

		_target:&PluginMetadata,

		_message:&PluginMessage,
	) -> bool {
		// Stub: every sender may message every target.
		true
	}

	/// List every registered plugin with its metadata, state, uptime from
	/// `StartedAt` (0 when unset) and last error.
	///
	/// Always returns `Ok`; the `Result` is part of the signature.
	pub async fn ListPlugins(&self) -> Result<Vec<PluginInfo>> {
		let mut result = Vec::new();

		let _ = self.plugins.scan::<String, ()>(.., |id, registry| {
			let metadata = registry.plugin.metadata().clone();

			result.push(PluginInfo {
				UptimeSecs:registry
					.StartedAt
					.map(|t| (Utc::now() - t).num_seconds() as u64)
					.unwrap_or(0),
				error:registry.error.clone(),
				id:id.clone(),
				metadata,
				state:registry.state,
			});

			std::ops::ControlFlow::Continue(())
		});

		Ok(result)
	}

	/// Await the plugin's `GetState`; `AirError::Plugin` for an unknown id.
	///
	/// # Errors
	///
	/// Returns `AirError::Plugin` for an unknown id, or the plugin's own
	/// error from `GetState`.
	pub async fn GetPluginState(
		&self,

		plugin_id:&str,
	) -> Result<serde_json::Value> {
		let plugin = self
			.plugins
			.read(plugin_id, |_, registry| registry.plugin.clone())
			.ok_or_else(|| {
				AirError::Plugin(format!("Plugin not found: {}", plugin_id))
			})?;

		plugin.GetState().await
	}

	/// Return the plugin's `permissions`.
	///
	/// # Errors
	///
	/// Returns `AirError::Plugin` for an unknown id.
	pub async fn GetPluginPermissions(
		&self,

		plugin_id:&str,
	) -> Result<Vec<PluginPermission>> {
		self.plugins
			.read(plugin_id, |_, registry| registry.plugin.permissions())
			.ok_or_else(|| {
				AirError::Plugin(format!("Plugin not found: {}", plugin_id))
			})
	}

	/// Run `ValidatePlugin` for every registered plugin and return `(id,
	/// result)` pairs in scan order.
	pub async fn ValidateAllPlugins(
		&self,
	) -> Vec<(String, PluginValidationResult)> {
		let mut Entries:Vec<(String, Arc<Box<dyn Plugin>>)> = Vec::new();

		let _ = self.plugins.scan::<String, ()>(.., |id, registry| {
			Entries.push((id.clone(), registry.plugin.clone()));

			std::ops::ControlFlow::Continue(())
		});

		let mut results = vec![];

		for (id, plugin) in Entries {
			results.push((id, self.ValidatePlugin(plugin.as_ref().as_ref())));
		}

		results
	}

	/// Check metadata, Air version and API version compatibility; returns
	/// `Invalid` with the error text on the first failure, else `Valid`.
	pub fn ValidatePlugin(&self, plugin:&dyn Plugin) -> PluginValidationResult {
		let metadata = plugin.metadata();

		// Validate metadata
		match self.ValidatePluginMetadata(metadata) {
			Err(e) => {
				return PluginValidationResult::Invalid(e.to_string());
			},

			Ok(_) => {},
		}

		// Check version compatibility
		match self.CheckAirVersionCompatibility(metadata) {
			Err(e) => {
				return PluginValidationResult::Invalid(format!(
					"Version compatibility error: {}",
					e
				));
			},

			Ok(_) => {},
		}

		// Check API version compatibility
		match self.CheckAPIVersionCompatibility(metadata) {
			Err(e) => {
				return PluginValidationResult::Invalid(format!(
					"API version compatibility error: {}",
					e
				));
			},

			Ok(_) => {},
		}

		PluginValidationResult::Valid
	}

	/// Return a JSON object mapping each plugin id to the list of dependency
	/// ids.
	///
	/// Always returns `Ok`; the `Result` is part of the signature.
	pub async fn GetDependencyGraph(&self) -> Result<serde_json::Value> {
		let mut graph = serde_json::Map::new();

		let _ = self.plugins.scan::<String, ()>(.., |id, registry| {
			let metadata = registry.plugin.metadata();

			let dependencies:Vec<String> = metadata
				.dependencies
				.iter()
				.map(|d| d.PluginID.clone())
				.collect();

			graph.insert(id.clone(), serde_json::json!(dependencies));

			std::ops::ControlFlow::Continue(())
		});

		Ok(serde_json::Value::Object(graph))
	}

	/// Return plugin ids in dependency order (dependencies before dependants)
	/// via a depth-first walk; optional dependencies are ignored.
	///
	/// # Errors
	///
	/// Returns the error from `VisitPluginForLoadOrder` when a registry read
	/// fails.
	pub async fn ResolveLoadOrder(&self) -> Result<Vec<String>> {
		// Depth-first post-order over non-optional dependencies.
		let mut visited = std::collections::HashSet::new();

		let mut order = vec![];

		let mut PluginIDs:Vec<String> = Vec::new();

		let _ = self.plugins.scan::<String, ()>(.., |ID, _| {
			PluginIDs.push(ID.clone());

			std::ops::ControlFlow::Continue(())
		});

		for plugin_id in &PluginIDs {
			self.VisitPluginForLoadOrder(
				plugin_id,
				&mut visited,
				&mut order,
				&self.plugins,
			)?;
		}

		Ok(order)
	}

	/// Depth-first visit: recurse into non-optional dependencies, then append
	/// `plugin_id` to `order`; an already visited id returns immediately.
	///
	/// # Errors
	///
	/// Returns the error from reading the plugin's registry entry or from a
	/// dependency visit.
	fn VisitPluginForLoadOrder(
		&self,

		plugin_id:&str,

		visited:&mut std::collections::HashSet<String>,

		order:&mut Vec<String>,

		plugins:&BBTreeMap<String, PluginRegistry>,
	) -> Result<()> {
		if visited.contains(plugin_id) {
			return Ok(());
		}

		visited.insert(plugin_id.to_string());

		let Dependencies:Vec<String> = A!(plugins.read(plugin_id, |_, registry| {
			registry
				.plugin
				.metadata()
				.dependencies
				.iter()
				.filter(|dep| !dep.optional)
				.map(|dep| dep.PluginID.clone())
				.collect()
		}) |> Default);

		for dep in Dependencies {
			self.VisitPluginForLoadOrder(&dep, visited, order, plugins)?;
		}

		order.push(plugin_id.to_string());

		Ok(())
	}

	/// Compare dot-separated components left to right; return `true` at the
	/// first component where `actual` is greater, `false` where it is less,
	/// `true` when all components are equal, and skip any component that
	/// fails to parse.
	pub fn VersionSatisfies(&self, actual:&str, required:&str) -> bool {
		let ActualParts:Vec<&str> = actual.split('.').collect();

		let RequiredParts:Vec<&str> = required.split('.').collect();

		for (i, required_part) in RequiredParts.iter().enumerate() {
			match (
				ActualParts.get(i).unwrap_or(&"0").parse::<u32>(),
				required_part.parse::<u32>(),
			) {
				(Ok(a), Ok(r)) => {
					if a > r {
						return true;
					} else if a < r {
						return false;
					}
				},

				_ => {},
			}
		}

		true
	}
}
