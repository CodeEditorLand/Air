//! # LibraryAir::Plugins::PluginLoader: plugin discovery and loading
//!
//! ## Contract
//!
//! - `PluginLoader { PluginPaths }`: discovery paths, defaulting to
//!   `/usr/local/lib/Air/plugins` and `~/.local/share/Air/plugins`;
//!   `AddPath(<Path>)` appends one.
//! - `DiscoverAll(&self) -> Result<Vec<PluginDiscoveryResult>>`: calls
//!   `DiscoverInPath` for each path, logs a warning on tag `extensions` when
//!   one fails, and returns the collected results.
//! - `DiscoverInPath(&self, <Path>) -> Result<Vec<PluginDiscoveryResult>>`:
//!   expands a leading `~` through `ConfigurationManager::ExpandPath` (the
//!   platform home directory, accepting both `/` and `\` after `~`), scans each
//!   subdirectory for a `plugin.json` manifest, parses it as `PluginManifest`
//!   and returns one result per manifest with `plugin_id` = `metadata.id`,
//!   `enabled: true`, in manifest-path order; a missing directory yields an
//!   empty list, an unreadable or invalid manifest is skipped, and an
//!   unreadable directory is an `AirError::FileSystem` error.
//! - `LoadFromDiscovery(&self, <Discovery>) -> Result<Arc<Box<dyn Plugin>>>`:
//!   reads `<Discovery>.ManifestPath`, parses the manifest, refuses a manifest
//!   whose `plugin.id` differs from `<Discovery>.plugin_id`, refuses an empty
//!   `main` or a `main` that does not exist beside the manifest, and returns a
//!   `LoadedPlugin` carrying the manifest metadata, sandbox configuration and
//!   resolved entry point (mechanism: `Result`).
//! - `LoadedPlugin` runs its `main` entry when it is a native executable: a
//!   Windows `.exe` or a Unix file with an execute bit. `OnLoad` and `OnStart`
//!   spawn the process with `AIR_PLUGIN_ID` and `AIR_PLUGIN_MANIFEST` in its
//!   environment and its working directory beside the manifest, capturing
//!   stdout/stderr lines into a bounded 200-line / 4096-character-per-line ring and the
//!   `extensions` dev log; `OnStop` and `OnUnload` kill and reap it. A
//!   JavaScript/TypeScript entry
//!   (`.js`/`.mjs`/`.cjs`/`.ts`/`.mts`/`.cts`), a `.wasm` module, a batch file
//!   or any other non-executable entry is refused by `OnLoad`/`OnStart` with
//!   `AirError::Plugin` naming the entry, because Air has no script or WASM
//!   plugin runtime.
//! - A child that exited on its own is detected on the next `OnLoad`/`OnStart`
//!   or `GetState` call: its exit status is recorded in `lastExit`, logged as
//!   an error, and the next spawn starts a fresh child. `GetState` answers
//!   `{ kind, lastExit, output, running }` so the manager and diagnostics can
//!   see the captured tail and whether the child is still alive.
//!
//! ## Limits
//!
//! - A plugin whose `main` is not a native executable is manifest-only: the
//!   loader returns it, but its first lifecycle hook refuses explicitly.
//!   Inter-plugin messages are refused by the trait default.
//! - A spawned plugin process is not sandboxed: `PluginSandboxConfig` is
//!   stored and reported but no OS-level memory/CPU/network/filesystem limit
//!   is applied, so a sandbox-enabled plugin still runs with the host user's
//!   rights. `MaxMemoryMb`, `MaxCPUPercent`, `NetworkAllowed`,
//!   `FilesystemAllowed`, `AllowedPaths` and `TimeoutSecs` are advisory; the
//!   only process controls are the inherited environment plus
//!   `AIR_PLUGIN_ID`/`AIR_PLUGIN_MANIFEST`, the working directory beside the
//!   manifest, a null stdin and captured stdout/stderr tails.
//! - Crash detection is pull-based: a crash is noticed only when `GetState`
//!   or the next `OnLoad`/`OnStart` reads the child, not through a background
//!   watcher, so the manager can report `running: true` until one of those
//!   calls happens. Captured output is an in-memory tail, not a log file; a
//!   plugin that floods stdout has older lines dropped, and stdin is closed.
//! - A plugin is a directory with a `plugin.json` manifest; loose files and
//!   manifests with another name are not discovered.

use std::{
	collections::VecDeque,
	path::{Path, PathBuf},
	process::Stdio,
	sync::Arc,
};

use async_trait::async_trait;

use crate::{
	AirError,
	Plugins::{
		Plugin::Trait as Plugin,
		PluginDiscoveryResult::Struct as PluginDiscoveryResult,
		PluginHooks::Trait as PluginHooks,
		PluginManifest::Struct as PluginManifest,
		PluginMetadata::Struct as PluginMetadata,
		PluginSandboxConfig::PluginSandboxConfig,
	},
	Result,
	dev_log,
};

/// How a plugin's `main` entry can be run.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Main_Kind {
	/// A native executable spawned as a child process.
	Executable,

	/// A JavaScript/TypeScript module; Air has no script runtime.
	Script,

	/// Anything else (a `.wasm` module, batch file, data file).
	Unsupported,
}

/// Classifies a `main` entry by its extension (and, on Unix, its execute bit).
fn Main_Kind_Of(Path:&Path) -> Main_Kind {
	let Extension = Path
		.extension()
		.and_then(|Each| Each.to_str())
		.unwrap_or("")
		.to_ascii_lowercase();

	if matches!(
		Extension.as_str(),
		"js" | "mjs" | "cjs" | "ts" | "mts" | "cts"
	) {
		return Main_Kind::Script;
	}

	#[cfg(windows)]
	{
		return match Extension.as_str() {
			"exe" => Main_Kind::Executable,

			_ => Main_Kind::Unsupported,
		};
	}

	#[cfg(unix)]
	{
		use std::os::unix::fs::PermissionsExt;

		let Executable = std::fs::metadata(Path)
			.map(|Meta| Meta.permissions().mode() & 0o111 != 0)
			.unwrap_or(false);

		return match Executable {
			true => Main_Kind::Executable,

			false => Main_Kind::Unsupported,
		};
	}

	#[cfg(not(any(windows, unix)))]
	{
		let _ = Extension;

		Main_Kind::Unsupported
	}
}

/// Maximum captured stdout/stderr lines retained for `GetState`.
const Max_Output_Lines:usize = 200;

/// Maximum characters retained from one captured output line.
const Max_Output_Line_Chars:usize = 4096;

/// Forwards one child stream's lines into the bounded capture ring and the
/// `extensions` dev log until the stream closes.
fn Capture_Stream<R>(
	Stream:R,
	Tag:&'static str,
	PluginID:String,
	Output:Arc<tokio::sync::Mutex<VecDeque<String>>>,
)
where
	R: tokio::io::AsyncRead + Unpin + Send + 'static,
{
	use tokio::io::{AsyncBufReadExt, BufReader};

	tokio::spawn(async move {
		let mut Lines = BufReader::new(Stream).lines();

		while let Ok(Some(Line)) = Lines.next_line().await {
			let Line = match Line.char_indices().nth(Max_Output_Line_Chars) {
				Some((At, _)) => format!("{}…", &Line[..At]),

				None => Line,
			};

			let Entry = format!("[{Tag}] {Line}");

			dev_log!("extensions", "[Plugin {}] {}", PluginID, Entry);

			let mut Guard = Output.lock().await;

			if Guard.len() >= Max_Output_Lines {
				Guard.pop_front();
			}

			Guard.push_back(Entry);
		}
	});
}

/// Plugin loaded from its manifest: manifest metadata, optional sandbox
/// configuration, resolved entry point and the running child process.
struct LoadedPlugin {
	metadata:PluginMetadata,

	sandbox:Option<PluginSandboxConfig>,

	/// Resolved `main` entry beside the manifest.
	main:PathBuf,

	/// The manifest path, passed to the child as `AIR_PLUGIN_MANIFEST`.
	manifest:PathBuf,

	/// How `main` can be run.
	kind:Main_Kind,

	/// The running `main` process, when one was spawned.
	child:tokio::sync::Mutex<Option<tokio::process::Child>>,

	/// Bounded recent stdout/stderr lines from the running child.
	output:Arc<tokio::sync::Mutex<VecDeque<String>>>,

	/// Exit status of the last child that exited on its own.
	last_exit:Arc<tokio::sync::Mutex<Option<String>>>,
}

impl LoadedPlugin {
	/// The explicit refusal for an entry this host cannot execute.
	fn Unexecutable(&self) -> AirError {
		AirError::Plugin(format!(
			"plugin '{}' main '{}' cannot be executed: Air has no {} plugin runtime; only a native executable entry is runnable",
			self.metadata.id,
			self.main.display(),
			match self.kind {
				Main_Kind::Script => "script",

				_ => "WASM or other",
			}
		))
	}

	/// Spawns `main` when no child is running; an already-running child is
	/// left alone and an exited child is replaced.
	async fn Spawn(&self) -> Result<()> {
		if self.kind != Main_Kind::Executable {
			return Err(self.Unexecutable());
		}

		let mut Guard = self.child.lock().await;

		if let Some(Child) = Guard.as_mut() {
			match Child.try_wait() {
				Ok(Some(Status)) => {
					let Code = Status.to_string();

					dev_log!(
						"extensions",
						"error: [Plugin {}] main process exited: {}",
						self.metadata.id,
						Code
					);

					*self.last_exit.lock().await = Some(Code);

					*Guard = None;
				},

				Ok(None) => return Ok(()),

				Err(Error) => {
					return Err(AirError::Plugin(format!(
						"plugin '{}' main process state could not be read: {Error}",
						self.metadata.id
					)));
				},
			}
		}

		let Directory = self
			.main
			.parent()
			.unwrap_or_else(|| Path::new("."));

		let mut Child = tokio::process::Command::new(&self.main)
			.current_dir(Directory)
			.env("AIR_PLUGIN_ID", &self.metadata.id)
			.env("AIR_PLUGIN_MANIFEST", &self.manifest)
			.stdin(Stdio::null())
			.stdout(Stdio::piped())
			.stderr(Stdio::piped())
			.spawn()
			.map_err(|Error| {
				AirError::Plugin(format!(
					"plugin '{}' main '{}' failed to start: {Error}",
					self.metadata.id,
					self.main.display()
				))
			})?;

		if let Some(Stdout) = Child.stdout.take() {
			Capture_Stream(
				Stdout,
				"stdout",
				self.metadata.id.clone(),
				Arc::clone(&self.output),
			);
		}

		if let Some(Stderr) = Child.stderr.take() {
			Capture_Stream(
				Stderr,
				"stderr",
				self.metadata.id.clone(),
				Arc::clone(&self.output),
			);
		}

		*Guard = Some(Child);

		Ok(())
	}

	/// Kills and reaps the running child, if any.
	async fn Stop(&self) -> Result<()> {
		let mut Guard = self.child.lock().await;

		if let Some(mut Child) = Guard.take() {
			if let Err(Error) = Child.start_kill() {
				return Err(AirError::Plugin(format!(
					"plugin '{}' main process could not be stopped: {Error}",
					self.metadata.id
				)));
			}

			let _ = Child.wait().await;
		}

		Ok(())
	}
}

#[async_trait]
impl PluginHooks for LoadedPlugin {
	async fn OnLoad(&self) -> Result<()> {
		// Loading a native-executable plugin starts it; a manifest-only plugin
		// refuses here instead of pretending it loaded.
		self.Spawn().await
	}

	async fn OnStart(&self) -> Result<()> { self.Spawn().await }

	async fn OnStop(&self) -> Result<()> { self.Stop().await }

	async fn OnUnload(&self) -> Result<()> { self.Stop().await }
}

#[async_trait]
impl Plugin for LoadedPlugin {
	fn metadata(&self) -> &PluginMetadata { &self.metadata }

	fn SandboxConfig(&self) -> PluginSandboxConfig {
		self.sandbox.clone().unwrap_or_default()
	}

	fn HasCapability(&self, capability:&str) -> bool {
		self.metadata.capabilities.iter().any(|Each| Each == capability)
	}

	/// Answers the live child state, the last self-exit status and the
	/// captured output tail.
	async fn GetState(&self) -> Result<serde_json::Value> {
		let Running = {
			let mut Guard = self.child.lock().await;

			let mut Exited:Option<String> = None;

			let Running = match Guard.as_mut() {
				Some(Child) => match Child.try_wait() {
					Ok(Some(Status)) => {
						Exited = Some(Status.to_string());

						false
					},

					Ok(None) => true,

					Err(_) => false,
				},

				None => false,
			};

			if Exited.is_some() {
				*Guard = None;
			}

			if let Some(Status) = Exited {
				*self.last_exit.lock().await = Some(Status);
			}

			Running
		};

		let LastExit = self.last_exit.lock().await.clone();

		let Output:Vec<String> =
			self.output.lock().await.iter().cloned().collect();

		Ok(serde_json::json!({
			"kind": match self.kind {
				Main_Kind::Executable => "executable",

				Main_Kind::Script => "script",

				Main_Kind::Unsupported => "unsupported",
			},
			"lastExit": LastExit,
			"output": Output,
			"running": Running,
		}))
	}
}

/// Plugin loader for discovering and loading plugins.
pub struct PluginLoader {
	/// Directories searched by `DiscoverAll`, in order.
	PluginPaths:Vec<String>,
}

impl PluginLoader {
	/// Create a loader with `/usr/local/lib/Air/plugins` and
	/// `~/.local/share/Air/plugins` as discovery paths.
	pub fn new() -> Self {
		Self {
			PluginPaths:vec![
				"/usr/local/lib/Air/plugins".to_string(),
				"~/.local/share/Air/plugins".to_string(),
			],
		}
	}

	/// Append `path` to the discovery paths.
	pub fn AddPath(&mut self, path:String) { self.PluginPaths.push(path); }

	/// Call `DiscoverInPath` for each configured path and collect the
	/// results; a failing path is logged and skipped.
	///
	/// Always returns `Ok`; the `Result` is part of the signature.
	pub async fn DiscoverAll(&self) -> Result<Vec<PluginDiscoveryResult>> {
		let mut results = vec![];

		for path in &self.PluginPaths {
			match self.DiscoverInPath(path).await {
				Ok(mut discovered) => {
					results.append(&mut discovered);
				},

				Err(e) => {
					dev_log!(
						"extensions",
						"warn: [PluginLoader] Failed to discover plugins in \
						 {}: {}",
						path,
						e
					);
				},
			}
		}

		Ok(results)
	}

	/// Scan `path` for plugin directories carrying a `plugin.json` manifest.
	///
	/// A missing directory yields an empty list; an unreadable or invalid
	/// manifest is skipped with a warning; an unreadable directory is an
	/// `AirError::FileSystem` error.
	pub async fn DiscoverInPath(
		&self,

		path:&str,
	) -> Result<Vec<PluginDiscoveryResult>> {
		dev_log!(
			"extensions",
			"[PluginLoader] Discovering plugins in: {}",
			path
		);

		// Use the shared expansion so `~/` and `~\` resolve against the
		// platform home directory (`dirs::home_dir()`, which is `$HOME` on
		// Unix and `%USERPROFILE%` on Windows) instead of reading `HOME`
		// directly. A `~name` form is not a home-relative path and stays
		// literal, as before.
		let Expanded = if path.is_empty() {
			PathBuf::from(path)
		} else if path == "~"
			|| path.starts_with("~/")
			|| path.starts_with("~\\")
		{
			crate::Configuration::ConfigurationManager::Struct::ExpandPath(
				path,
			)?
		} else {
			PathBuf::from(path)
		};

		if !Expanded.exists() {
			return Ok(Vec::new());
		}

		let mut Results:Vec<PluginDiscoveryResult> = Vec::new();

		let mut Entries =
			tokio::fs::read_dir(&Expanded).await.map_err(|e| {
				AirError::FileSystem(format!(
					"Failed to read plugin directory {}: {}",
					Expanded.display(),
					e
				))
			})?;

		while let Some(Entry) = Entries.next_entry().await.map_err(|e| {
			AirError::FileSystem(format!(
				"Failed to read plugin directory entry in {}: {}",
				Expanded.display(),
				e
			))
		})? {
			let Dir = Entry.path();

			if !Dir.is_dir() {
				continue;
			}

			let ManifestPath = Dir.join("plugin.json");

			let Ok(Text) = tokio::fs::read_to_string(&ManifestPath).await
			else {
				continue;
			};

			let Manifest = match serde_json::from_str::<PluginManifest>(&Text) {
				Ok(Manifest) => Manifest,

				Err(e) => {
					dev_log!(
						"extensions",
						"warn: [PluginLoader] invalid manifest {}: {}",
						ManifestPath.display(),
						e
					);

					continue;
				},
			};

			let plugin_id = Manifest.plugin.id.clone();

			Results.push(PluginDiscoveryResult {
				enabled:true,

				ManifestPath:ManifestPath.to_string_lossy().to_string(),

				metadata:Manifest.plugin,

				plugin_id,
			});
		}

		// `read_dir` yields entries in filesystem order; sort so discovery
		// output is stable across filesystems and operating systems.
		Results.sort_by(|A, B| A.ManifestPath.cmp(&B.ManifestPath));

		Ok(Results)
	}

	/// Load the plugin described by `discovery`: read and parse its manifest,
	/// check the id and entry point, and return a `LoadedPlugin`.
	///
	/// # Errors
	///
	/// Returns `AirError::Plugin` when the manifest cannot be read or parsed,
	/// names another id, declares an empty `main`, or the `main` entry does
	/// not exist beside the manifest.
	pub async fn LoadFromDiscovery(
		&self,

		discovery:&PluginDiscoveryResult,
	) -> Result<Arc<Box<dyn Plugin>>> {
		let ManifestPath = PathBuf::from(&discovery.ManifestPath);

		let Text = std::fs::read_to_string(&ManifestPath).map_err(|e| {
			AirError::Plugin(format!(
				"cannot read manifest {}: {}",
				ManifestPath.display(),
				e
			))
		})?;

		let Manifest =
			serde_json::from_str::<PluginManifest>(&Text).map_err(|e| {
				AirError::Plugin(format!(
					"invalid manifest {}: {}",
					ManifestPath.display(),
					e
				))
			})?;

		if Manifest.plugin.id != discovery.plugin_id {
			return Err(AirError::Plugin(format!(
				"manifest id '{}' does not match discovery id '{}'",
				Manifest.plugin.id, discovery.plugin_id
			)));
		}

		if Manifest.main.is_empty() {
			return Err(AirError::Plugin(format!(
				"plugin '{}' declares an empty main entry",
				discovery.plugin_id
			)));
		}

		let MainPath = ManifestPath
			.parent()
			.unwrap_or_else(|| std::path::Path::new("."))
			.join(&Manifest.main);

		if !MainPath.exists() {
			return Err(AirError::Plugin(format!(
				"plugin '{}' entry {} does not exist",
				discovery.plugin_id,
				MainPath.display()
			)));
		}

		let Kind = Main_Kind_Of(&MainPath);

		dev_log!("extensions", "Loaded plugin '{}'", discovery.plugin_id);

		Ok(Arc::new({
			let Eliminated:Box<dyn Plugin> = Box::new(LoadedPlugin {
				metadata:Manifest.plugin,

				sandbox:Manifest.sandbox,

				child:tokio::sync::Mutex::new(None),

				kind:Kind,

				last_exit:Arc::new(tokio::sync::Mutex::new(None)),

				main:MainPath,

				manifest:ManifestPath,

				output:Arc::new(tokio::sync::Mutex::new(VecDeque::new())),
			});

			Eliminated
		}))
	}
}

impl Default for PluginLoader {
	fn default() -> Self { Self::new() }
}
