//! # Air::Daemon::DaemonManager: daemon lifecycle
//!
//! ## Contract
//!
//! - `DaemonManager::New(<PIDFilePath>) -> Result<Self>`: manager for
//!   `<PIDFilePath>` or the platform default, with platform info detected.
//! - `AcquireLock(&self) -> Result<()>`: refuses when a shutdown was requested
//!   or a PID file names a live Air process; otherwise writes
//!   `<pid>|<timestamp>|CHECKSUM:<sha256>` to a `.tmp` sibling, renames it to
//!   the PID file and sets `IsRunning`.
//! - `IsAlreadyRunning(&self) -> Result<bool>`: reads the PID file, treats a
//!   malformed file as stale, cleans a stale file and reports whether the PID
//!   names a live Air process.
//! - `ReleaseLock(&self) -> Result<()>`: clears `IsRunning` and the checksum,
//!   then removes the PID file and any `.tmp` sibling.
//! - `GetStatus(&self) -> Result<DaemonStatus>`: snapshot of the running flag,
//!   PID file existence, PID, platform, service name and shutdown flag.
//! - `GenerateServiceFile`/`InstallService`/`UninstallService`: systemd unit,
//!   launchd plist or Windows XML configuration for `Air-daemon`.
//! - `MUST NOT` start a second instance when the PID file names a live Air
//!   process (mechanism: the `IsAlreadyRunning` check in `AcquireLock`,
//!   returning `ServiceUnavailable`).
//!
//! ## Limits
//!
//! - The duplicate check is not an OS-level lock: two processes starting at the
//!   same moment can both pass it. The PID file's checksum is never compared
//!   because the parser looks for `CHECKSUM:` in `parts[1]` while the file
//!   stores it in `parts[2]`.
//! - Process liveness is decided by `ps`/`tasklist` output containing `Air` or
//!   `daemon`; a reused PID running another program reads as not running.
//! - Service installation writes the file and, on systemd, runs `systemctl
//!   daemon-reload`; it does not enable, start or register the service. The
//!   launchd and Windows paths only write the file.
//! - No Mountain coordination and no state persistence across restarts live
//!   here: `RequestShutdown` and `ClearShutdownRequest` only set a flag, and
//!   `New` never fails.
//! - On non-Windows targets the three service methods return
//!   `ServiceUnavailable` for `Platform::Windows`.

use std::{
	fs,
	path::PathBuf,
	sync::{
		Arc,
		atomic::{AtomicBool, Ordering},
	},
	time::Duration,
};

use tokio::sync::Mutex;

use sha2::{Digest, Sha256};

use crate::{
	AirError,
	Daemon::{
		DaemonStatus::DaemonStatus,
		Platform::Enum as Platform,
		PlatformInfo::Struct as PlatformInfo,
	},
	Result,
	dev_log,
};

/// Daemon lifecycle manager: PID file, service files and shutdown flag.
#[derive(Debug)]
pub struct DaemonManager {

	/// PID file path
	PIDFilePath:PathBuf,

	/// Whether daemon is running
	IsRunning:Arc<AtomicBool>,

	/// Platform-specific daemon info
	PlatformInfo:PlatformInfo,

	/// Lock for atomic PID file operations (prevents race conditions)
	PidLock:Arc<Mutex<()>>,

	/// Checksum for PID file integrity verification
	PIDChecksum:Arc<Mutex<Option<String>>>,

	/// Graceful shutdown flag
	ShutdownRequested:Arc<AtomicBool>,
}

impl DaemonManager {

	/// Create a manager for `PIDFilePath`, or the platform default when
	/// `None`, with platform info detected and both flags cleared.
	///
	/// # Errors
	///
	/// Never returns `Err` today; the `Result` is kept for the call site.
	pub fn New(PIDFilePath:Option<PathBuf>) -> Result<Self> {
		let PIDFilePath =
			PIDFilePath.unwrap_or_else(|| Self::DefaultPIDFilePath());

		let PlatformInfo = Self::DetectPlatformInfo();

		Ok(Self {
			IsRunning:Arc::new(AtomicBool::new(false)),
			PIDChecksum:Arc::new(Mutex::new(None)),
			PIDFilePath,
			PidLock:Arc::new(Mutex::new(())),
			PlatformInfo,
			ShutdownRequested:Arc::new(AtomicBool::new(false)),
		})
	}

	/// Return the platform default PID path: `/var/run/Air.pid` on Linux,
	/// `<temp_dir>/Air/Air.pid` on macOS, `C:\ProgramData\Air\Air.pid` on
	/// Windows and `./Air.pid` otherwise.
	fn DefaultPIDFilePath() -> PathBuf {
		let platform = Self::DetectPlatform();

		match platform {
			Platform::Linux => PathBuf::from("/var/run/Air.pid"),

			// Dedicated subdir of the per-user temp dir so AcquireLock's
			// `chmod 0o700` on the parent succeeds; chmodding a shared
			// directory such as /tmp fails with EPERM.
			Platform::MacOS => std::env::temp_dir().join("Air").join("Air.pid"),

			Platform::Windows => PathBuf::from("C:\\ProgramData\\Air\\Air.pid"),

			Platform::Unknown => PathBuf::from("./Air.pid"),
		}
	}

	/// Map `cfg!(target_os)` onto the `Platform` variants.
	fn DetectPlatform() -> Platform {
		if cfg!(target_os = "linux") {
			Platform::Linux
		} else if cfg!(target_os = "macos") {
			Platform::MacOS
		} else if cfg!(target_os = "windows") {
			Platform::Windows
		} else {
			Platform::Unknown
		}
	}

	/// Build `PlatformInfo` with the detected platform, service name
	/// `Air-daemon` and the `USER` or `USERNAME` environment value.
	fn DetectPlatformInfo() -> PlatformInfo {
		let platform = Self::DetectPlatform();

		let ServiceName = "Air-daemon".to_string();

		// Get current user
		let RunAsUser = std::env::var("USER")
			.ok()
			.or_else(|| std::env::var("USERNAME").ok());

		PlatformInfo { Platform:platform, RunAsUser, ServiceName }
	}

	/// Take the PID lock and the single-instance slot: refuse when shutdown
	/// was requested or `IsAlreadyRunning` is true, then write the PID file
	/// through a `.tmp` sibling (directory `0o700`, file `0o600` on Unix),
	/// record its checksum and set `IsRunning`.
	///
	/// # Errors
	///
	/// Returns `AirError::Internal` when the lock is not acquired within 30 s,
	/// `ServiceUnavailable` when shutdown was requested or the daemon is
	/// already running, and `FileSystem` when the directory, temp file,
	/// rename or permissions step fails.
	pub async fn AcquireLock(&self) -> Result<()> {
		dev_log!("daemon", "[Daemon] Acquiring daemon lock...");

		// One guard held for the rest of the method: locking the same mutex
		// again inside the guarded region would deadlock.
		let _lock = match tokio::time::timeout(
			Duration::from_secs(30),

			self.PidLock.lock(),
		)
		.await
		{
			Ok(Guard) => Guard,

			Err(_) => {
				return Err(AirError::Internal(
					"Timeout acquiring PID lock".to_string(),
				));
			},
		};

		// Check if shutdown has been requested
		if self.ShutdownRequested.load(Ordering::Acquire) {
			return Err(AirError::ServiceUnavailable(
				"Shutdown requested, cannot acquire lock".to_string(),
			));
		}

		// Check if PID file exists and process is running with validation
		if self.IsAlreadyRunning().await? {
			return Err(AirError::ServiceUnavailable(
				"Air daemon is already running".to_string(),
			));
		}

		// Create PID directory with secure permissions if it doesn't exist
		let TempDir =
			PathBuf::from(format!("{}.tmp", self.PIDFilePath.display()));

		match self.PIDFilePath.parent() {
			Some(parent) => {
				fs::create_dir_all(parent).map_err(|e| {
					AirError::FileSystem(format!(
						"Failed to create PID directory: {}",

						e
					))
				})?;

				// Set secure permissions on directory (user only)
				#[cfg(unix)]
				{
					use std::os::unix::fs::PermissionsExt;

					let perms = fs::Permissions::from_mode(0o700);

					fs::set_permissions(parent, perms).map_err(|e| {
						AirError::FileSystem(format!(
							"Failed to set directory permissions: {}",

							e
						))
					})?;
				}
			},

			None => {},
		}

		// Generate PID content with checksum for validation
		let pid = std::process::id();

		let timestamp = A!(Since(std::time::SystemTime::now()));

		let PIDContent = format!("{}|{}", pid, timestamp);

		// Calculate checksum for integrity verification
		let mut hasher = Sha256::new();

		hasher.update(PIDContent.as_bytes());

		// Lowercase hex digest; `hex::encode` does not rely on `LowerHex`,
		// which sha2 0.11 dropped from `finalize()`'s output.
		let checksum = hex::encode(hasher.finalize());

		// Write to temporary file first (atomic operation)
		let TempFileContent = format!("{}|CHECKSUM:{}", PIDContent, checksum);

		fs::write(&TempDir, &TempFileContent).map_err(|e| {
			AirError::FileSystem(format!(
				"Failed to write temporary PID file: {}",

				e
			))
		})?;

		// Atomic rename to avoid partial writes
		#[cfg(unix)]
		fs::rename(&TempDir, &self.PIDFilePath).map_err(|e| {
			// Rollback: clean up temp file on failure
			let _ = fs::remove_file(&TempDir);

			AirError::FileSystem(format!("Failed to rename PID file: {}", e))
		})?;

		#[cfg(not(unix))]
		fs::rename(&TempDir, &self.PIDFilePath).map_err(|e| {
			let _ = fs::remove_file(&TempDir);

			AirError::FileSystem(format!("Failed to rename PID file: {}", e))
		})?;

		// Store checksum for later validation
		*self.PIDChecksum.lock().await = Some(checksum);

		// Set running state
		self.IsRunning.store(true, Ordering::Release);

		// Set secure permissions on PID file
		#[cfg(unix)]
		{
			use std::os::unix::fs::PermissionsExt;

			let perms = fs::Permissions::from_mode(0o600);

			match fs::set_permissions(&self.PIDFilePath, perms) {
				Err(e) => {
					dev_log!(
						"daemon",

						"warn: [Daemon] Failed to set PID file permissions: {}",

						e
					);
				},

				Ok(_) => {},
			}
		}

		dev_log!("daemon", "[Daemon] Daemon lock acquired (PID: {})", pid);

		Ok(())
	}

	/// Report whether the PID file names a live Air process.
	///
	/// A missing file returns `Ok(false)`; a malformed file is logged, cleaned
	/// and returns `Ok(false)`; a PID that is not running is cleaned and
	/// returns `Ok(false)`.
	///
	/// # Errors
	///
	/// Returns `AirError::FileSystem` when the PID file cannot be read, its
	/// PID does not parse, or stale-file cleanup fails.
	pub async fn IsAlreadyRunning(&self) -> Result<bool> {
		if !self.PIDFilePath.exists() {
			dev_log!("daemon", "[Daemon] PID file does not exist");

			return Ok(false);
		}

		// Read PID from file
		let PIDContent =
			fs::read_to_string(&self.PIDFilePath).map_err(|e| {
				AirError::FileSystem(format!("Failed to read PID file: {}", e))
			})?;

		// Parse PID content with checksum
		let parts:Vec<&str> = PIDContent.split('|').collect();

		if parts.len() < 2 {
			dev_log!(
				"daemon",

				"warn: [Daemon] Invalid PID file format, treating as stale"
			);

			self.CleanupStalePIDFile().await?;

			return Ok(false);
		}

		let pid:u32 = parts[0].trim().parse().map_err(|e| {
			dev_log!("daemon", "warn: [Daemon] Invalid PID in file: {}", e);

			AirError::FileSystem("Invalid PID file content".to_string())
		})?;

		// The stored checksum sits in parts[2] (after the timestamp in
		// parts[1]), so this branch never matches a file written by
		// AcquireLock. A mismatch would report running without deleting.
		if parts.len() >= 3 && parts[1].starts_with("CHECKSUM:") {
			let StoredChecksum = &parts[1][9..]; // Remove "CHECKSUM:" prefix

			let CurrentChecksum = self.PIDChecksum.lock().await;

			match *CurrentChecksum {
				Some(ref cksum) => {
					if cksum != StoredChecksum {
						dev_log!(
							"daemon",

							"warn: [Daemon] PID file checksum mismatch, file \
							 may be corrupted"
						); // Don't automatically delete - could be a different daemon instance

						return Ok(true);
					}
				},

				None => {},
			}
		}

		// Check if process exists with validation
		let IsRunning = Self::ValidateProcess(pid);

		if !IsRunning {
			// Clean up stale PID file with validation
			dev_log!(
				"daemon",

				"warn: [Daemon] Detected stale PID file for PID {}",

				pid
			);

			self.CleanupStalePIDFile().await?;
		}

		Ok(IsRunning)
	}

	/// Check whether `pid` names a live process whose command line contains
	/// `Air` or `daemon`, using `ps` on Unix and `tasklist` on Windows.
	///
	/// A failed command or a failed spawn returns `false`.
	fn ValidateProcess(pid:u32) -> bool {
		#[cfg(unix)]
		{
			use std::process::Command;

			let output =
				Command::new("ps").arg("-p").arg(pid.to_string()).output();

			match output {
				Ok(output) => {
					if output.status.success() {
						let stdout = String::from_utf8_lossy(&output.stdout);

						// Validate it's actually an Air daemon process
						stdout.lines().skip(1).any(|line| {
							line.contains("Air") || line.contains("daemon")
						})
					} else {
						false
					}
				},

				Err(e) => {
					dev_log!(
						"daemon",

						"error: [Daemon] Failed to check process status: {}",

						e
					);

					false
				},
			}
		}

		#[cfg(windows)]
		{
			use std::process::Command;

			let output = Command::new("tasklist")
				.arg("/FI")
				.arg(format!("PID eq {}", pid))
				.arg("/FO")
				.arg("CSV")
				.output();

			match output {
				Ok(output) => {
					if output.status.success() {
						let stdout = String::from_utf8_lossy(&output.stdout);

						stdout.lines().any(|line| {
							line.contains(&pid.to_string())

								&& (line.contains("Air")
									|| line.contains("daemon"))
						})
					} else {
						false
					}
				},

				Err(e) => {
					dev_log!(
						"daemon",

						"error: [Daemon] Failed to check process status: {}",

						e
					);

					false
				},
			}
		}
	}

	/// Delete the PID file when its content starts with a digit. A read
	/// failure is logged and ignored.
	///
	/// # Errors
	///
	/// Returns `AirError::FileSystem` when the file exists but cannot be
	/// removed.
	async fn CleanupStalePIDFile(&self) -> Result<()> {
		if !self.PIDFilePath.exists() {
			return Ok(());
		}

		// Verify the file is actually stale before deleting
		let content = fs::read_to_string(&self.PIDFilePath)
			.map_err(|e| {
				dev_log!(
					"daemon",

					"warn: [Daemon] Cannot verify stale PID file: {}",

					e
				);

				return false;
			})
			.ok();

		match content {
			Some(content) => {
				if content.starts_with(|c:char| c.is_numeric()) {
					// Clean up the stale PID file
					match fs::remove_file(&self.PIDFilePath) {
						Err(e) => {
							dev_log!(
								"daemon",

								"warn: [Daemon] Failed to remove stale PID \
								 file: {}",
								e
							);

							return Err(AirError::FileSystem(format!(
								"Failed to remove stale PID file: {}",

								e
							)));
						},

						Ok(_) => {},
					}

					dev_log!("daemon", "[Daemon] Cleaned up stale PID file");
				}
			},

			None => {},
		}

		Ok(())
	}

	/// Take the PID lock, clear `IsRunning` and the checksum, remove the PID
	/// file when present and remove any `.tmp` sibling.
	///
	/// # Errors
	///
	/// Returns `AirError::FileSystem` when the PID file exists but cannot be
	/// removed; the temp-file removal is best-effort.
	pub async fn ReleaseLock(&self) -> Result<()> {
		dev_log!("daemon", "[Daemon] Releasing daemon lock...");

		// Acquire lock for atomic cleanup
		let _lock = self.PidLock.lock().await;

		// Set running state before cleanup
		self.IsRunning.store(false, Ordering::Release);

		// Clear checksum
		*self.PIDChecksum.lock().await = None;

		// Remove PID file with validation
		if self.PIDFilePath.exists() {
			match fs::remove_file(&self.PIDFilePath) {
				Ok(_) => {
					dev_log!(
						"daemon",

						"[Daemon] PID file removed successfully"
					);
				},

				Err(e) => {
					dev_log!(
						"daemon",

						"error: [Daemon] Failed to remove PID file: {}",

						e
					);

					return Err(AirError::FileSystem(format!(
						"Failed to remove PID file: {}",

						e
					)));
				},
			}
		}

		// Try to clean up any temporary files
		let TempDir =
			PathBuf::from(format!("{}.tmp", self.PIDFilePath.display()));

		if TempDir.exists() {
			let _ = fs::remove_file(&TempDir);
		}

		dev_log!("daemon", "[Daemon] Daemon lock released");

		Ok(())
	}

	/// Read the `IsRunning` flag.
	pub async fn IsRunning(&self) -> bool {
		self.IsRunning.load(Ordering::Acquire)
	}

	/// Set the shutdown-requested flag so `AcquireLock` refuses.
	///
	/// # Errors
	///
	/// Never returns `Err` today; the `Result` is kept for the call site.
	pub async fn RequestShutdown(&self) -> Result<()> {
		dev_log!("daemon", "[Daemon] Requesting graceful shutdown...");

		self.ShutdownRequested.store(true, Ordering::Release);

		Ok(())
	}

	/// Clear the shutdown-requested flag.
	///
	/// # Errors
	///
	/// Never returns `Err` today; the `Result` is kept for the call site.
	pub async fn ClearShutdownRequest(&self) -> Result<()> {
		dev_log!("daemon", "[Daemon] Clearing shutdown request");

		self.ShutdownRequested.store(false, Ordering::Release);

		Ok(())
	}

	/// Read the shutdown-requested flag.
	pub async fn IsShutdownRequested(&self) -> bool {
		self.ShutdownRequested.load(Ordering::Acquire)
	}

	/// Build a status snapshot from the flags, the PID file and the platform
	/// info.
	///
	/// # Errors
	///
	/// Never returns `Err` today; the `Result` is kept for the call site.
	pub async fn GetStatus(&self) -> Result<DaemonStatus> {
		let IsRunning = self.IsRunning().await;

		let PIDFileExists = self.PIDFilePath.exists();

		let pid = if PIDFileExists {
			fs::read_to_string(&self.PIDFilePath).ok().and_then(|content| {
				content.split('|').next().and_then(|s| s.trim().parse().ok())
			})
		} else {
			None
		};

		Ok(DaemonStatus {
			IsRunning,
			PID:pid,
			PIDFileExists,
			Platform:self.PlatformInfo.Platform.clone(),
			ServiceName:self.PlatformInfo.ServiceName.clone(),
			ShutdownRequested:self.IsShutdownRequested().await,
		})
	}

	/// Generate the service file text for the detected platform.
	///
	/// # Errors
	///
	/// Returns `AirError::ServiceUnavailable` for `Platform::Unknown` or
	/// `Platform::Windows` on a non-Windows target, and `FileSystem` when the
	/// current executable path cannot be read on Linux.
	pub fn GenerateServiceFile(&self) -> Result<String> {
		match self.PlatformInfo.Platform {
			Platform::Linux => self.GenerateSystemdService(),

			Platform::MacOS => self.GenerateLaunchdService(),

			#[cfg(target_os = "windows")]
			Platform::Windows => self.GenerateWindowsService(),

			#[cfg(not(target_os = "windows"))]
			Platform::Windows => {
				Err(AirError::ServiceUnavailable(
					"Windows service generation not available on this platform"
						.to_string(),
				))
			},

			Platform::Unknown => {
				Err(AirError::ServiceUnavailable(
					"Unknown platform, cannot generate service file"
						.to_string(),
				))
			},
		}
	}

	/// Build a systemd unit running the current executable as
	/// `RunAsUser` (or `root`) with `Type=notify` and `Restart=always`.
	///
	/// # Errors
	///
	/// Returns `AirError::FileSystem` when the current executable path cannot
	/// be read.
	fn GenerateSystemdService(&self) -> Result<String> {
		let ExePath = std::env::current_exe().map_err(|e| {
			AirError::FileSystem(format!(
				"Failed to get executable path: {}",

				e
			))
		})?;

		let user = self.PlatformInfo.RunAsUser.as_deref().unwrap_or("root");

		let group = self.PlatformInfo.RunAsUser.as_deref().unwrap_or("root");

		let ServiceContent = format!(
			r#"[Unit]
Description=Air Daemon - Background service for Land code editor
Documentation=man:Air(1)
After=network-online.target
Wants=network-online.target
StartLimitIntervalSec=0

[Service]
Type=notify
NotifyAccess=all
ExecStart={}
ExecStop=/bin/kill -s TERM $MAINPID
Restart=always
RestartSec=5
StartLimitBurst=3
User={}
Group={}
Environment=RUST_LOG=info
Environment=DAEMON_MODE=systemd
Nice=-5
LimitNOFILE=65536
LimitNPROC=4096

# Security hardening
NoNewPrivileges=true
PrivateTmp=true
ProtectSystem=strict
ProtectHome=true
ReadWritePaths=/var/log/Air /var/run/Air
RestrictAddressFamilies=AF_UNIX AF_INET AF_INET6
RestrictRealtime=true

[Install]
WantedBy=multi-user.target
"#,
			ExePath.display(),

			user,

			group
		);

		Ok(ServiceContent)
	}

	/// Build a launchd plist labelled with `ServiceName`, running the current
	/// executable with `--daemon --mode=launchd` as `RunAsUser` (or `root`).
	fn GenerateLaunchdService(&self) -> Result<String> {
		let ExePath = std::env::current_exe()
			.map(|p| p.display().to_string())
			.unwrap_or_else(|_| "/usr/local/bin/Air".to_string());

		let user = self.PlatformInfo.RunAsUser.as_deref().unwrap_or("root");

		let ServiceContent = format!(
			r#"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
    <key>Label</key>
    <string>{}</string>

    <key>ProgramArguments</key>
    <array>
        <string>{}</string>
        <string>--daemon</string>
        <string>--mode=launchd</string>
    </array>

    <key>RunAtLoad</key>
    <true/>

    <key>KeepAlive</key>
    <dict>
        <key>SuccessfulExit</key>
        <false/>
        <key>Crashed</key>
        <true/>
    </dict>

    <key>ThrottleInterval</key>
    <integer>5</integer>

    <key>UserName</key>
    <string>{}</string>

    <key>StandardOutPath</key>
    <string>/var/log/Air/daemon.log</string>

    <key>StandardErrorPath</key>
    <string>/var/log/Air/daemon.err</string>

    <key>WorkingDirectory</key>
    <string>/var/lib/Air</string>

    <key>ProcessType</key>
    <string>Background</string>

    <key>Nice</key>
    <integer>-5</integer>

    <key>SoftResourceLimits</key>
    <dict>
        <key>NumberOfFiles</key>
        <integer>65536</integer>
    </dict>

    <key>HardResourceLimits</key>
    <dict>
        <key>NumberOfFiles</key>
        <integer>65536</integer>
    </dict>

    <key>EnvironmentVariables</key>
    <dict>
        <key>RUST_LOG</key>
        <string>info</string>
        <key>DAEMON_MODE</key>
        <string>launchd</string>
    </dict>
</dict>
</plist>
"#,
			&self.PlatformInfo.ServiceName, ExePath, user
		);

		Ok(ServiceContent)
	}

	/// Build a winsvc-compatible XML service configuration for
	/// `ServiceName`. It is a file only: no service is registered with the
	/// Service Control Manager.
	///
	/// # Errors
	///
	/// Never returns `Err` today; the `Result` is kept for the call site.
	#[cfg(target_os = "windows")]
	fn GenerateWindowsService(&self) -> Result<String> {
		let ExePath = std::env::current_exe()
			.map(|p| p.display().to_string())
			.unwrap_or_else(|_| "C:\\Program Files\\Air\\Air.exe".to_string());

		// Generate winsvc-compatible XML configuration
		let ServiceContent = format!(
			r#"<service>
		  <id>{}</id>
		  <name>{}</name>
		  <description>{}</description>
		  <executable>{}</executable>

    <arguments>--daemon --mode=windows</arguments>

    <startmode>Automatic</startmode>
    <delayedAutoStart>true</delayedAutoStart>

    <log mode="roll">
        <sizeThreshold>10240</sizeThreshold>
        <keepFiles>8</keepFiles>
    </log>

    <onfailure action="restart" delay="10 sec"/>
    <onfailure action="restart" delay="20 sec"/>
    <onfailure action="restart" delay="60 sec"/>

    <resetfailure>1 hour</resetfailure>

    <depend>EventLog</depend>
    <depend>TcpIp</depend>

    <serviceaccount>
        <domain>.</domain>
        <user>LocalSystem</user>
        <password></password>
        <allowservicelogon>true</allowservicelogon>
    </serviceaccount>

    <workingdirectory>C:\Program Files\Air</workingdirectory>

    <env name="RUST_LOG" value="info"/>
    <env name="DAEMON_MODE" value="windows"/>
</service>
"#,
			&self.PlatformInfo.ServiceName,

			"Air Daemon Service",

			"Background service for Land code editor",

			ExePath
		);

		Ok(ServiceContent)
	}

	/// Install the service file for the detected platform: writes
	/// `/etc/systemd/system/<ServiceName>.service` or
	/// `/Library/LaunchDaemons/<ServiceName>.plist` (or the Windows XML).
	///
	/// # Errors
	///
	/// Returns `AirError::Configuration` when the generated content fails the
	/// format check, `FileSystem` when writing, renaming or setting
	/// permissions fails, and `ServiceUnavailable` for `Unknown` or
	/// non-Windows `Windows`.
	pub async fn InstallService(&self) -> Result<()> {
		dev_log!("daemon", "[Daemon] Installing system service...");

		match self.PlatformInfo.Platform {
			Platform::Linux => self.InstallSystemdService().await,

			Platform::MacOS => self.InstallLaunchdService().await,

			#[cfg(target_os = "windows")]
			Platform::Windows => self.InstallWindowsService().await,

			#[cfg(not(target_os = "windows"))]
			Platform::Windows => {
				Err(AirError::ServiceUnavailable(
					"Windows service installation not available on this \
					 platform"
						.to_string(),
				))
			},

			Platform::Unknown => {
				Err(AirError::ServiceUnavailable(
					"Unknown platform, cannot install service".to_string(),
				))
			},
		}
	}

	/// Write the systemd unit through a `.tmp` sibling, set mode `0o644` and
	/// run `systemctl daemon-reload`. The reload result is ignored.
	///
	/// # Errors
	///
	/// Returns `AirError::Configuration` when the generated unit lacks
	/// `[Unit]` or `[Service]`, and `FileSystem` when writing or renaming
	/// fails.
	async fn InstallSystemdService(&self) -> Result<()> {
		let ServiceFileContent = self.GenerateSystemdService()?;

		let ServiceFilePath = format!(
			"/etc/systemd/system/{}.service",

			self.PlatformInfo.ServiceName
		);

		// Create temporary file for atomic write
		let TempPath = format!("{}.tmp", ServiceFilePath);

		// Validate service content
		if !ServiceFileContent.contains("[Unit]")

			|| !ServiceFileContent.contains("[Service]")

		{
			return Err(AirError::Configuration(
				"Generated service file is invalid".to_string(),
			));
		}

		// Write to temporary file first
		fs::write(&TempPath, &ServiceFileContent).map_err(|e| {
			AirError::FileSystem(format!(
				"Failed to write temporary service file: {}",

				e
			))
		})?;

		// Atomic rename
		#[cfg(unix)]
		fs::rename(&TempPath, &ServiceFilePath).map_err(|e| {
			let _ = fs::remove_file(&TempPath);

			AirError::FileSystem(format!(
				"Failed to rename service file: {}",

				e
			))
		})?;

		#[cfg(not(unix))]
		fs::rename(&TempPath, &ServiceFilePath).map_err(|e| {
			let _ = fs::remove_file(&TempPath);

			AirError::FileSystem(format!(
				"Failed to rename service file: {}",

				e
			))
		})?;

		// Set proper permissions
		#[cfg(unix)]
		{
			use std::os::unix::fs::PermissionsExt;

			let perms = fs::Permissions::from_mode(0o644);

			fs::set_permissions(&ServiceFilePath, perms)
				.map_err(|e| {
					dev_log!(
						"daemon",

						"error: [Daemon] Failed to set service file \
						 permissions: {}",
						e
					);
				})
				.ok();
		}

		dev_log!(
			"daemon",

			"[Daemon] Systemd service installed at {}",

			ServiceFilePath
		);

		// Run daemon-reload to notify systemd
		let _ = tokio::process::Command::new("systemctl")
			.args(["daemon-reload"])
			.output()
			.await;

		Ok(())
	}

	/// Write the launchd plist through a `.tmp` sibling and set mode `0o644`;
	/// it is not loaded.
	///
	/// # Errors
	///
	/// Returns `AirError::Configuration` when the generated plist lacks the
	/// XML and DOCTYPE headers, and `FileSystem` when writing or renaming
	/// fails.
	async fn InstallLaunchdService(&self) -> Result<()> {
		let ServiceFileContent = self.GenerateLaunchdService()?;

		let ServiceFilePath = format!(
			"/Library/LaunchDaemons/{}.plist",

			self.PlatformInfo.ServiceName
		);

		// Create temporary file for atomic write
		let TempPath = format!("{}.tmp", ServiceFilePath);

		// Validate plist content
		if !ServiceFileContent.contains("<?xml")

			|| !ServiceFileContent.contains("<!DOCTYPE plist")

		{
			return Err(AirError::Configuration(
				"Generated plist file is invalid".to_string(),
			));
		}

		// Write to temporary file first
		fs::write(&TempPath, &ServiceFileContent).map_err(|e| {
			AirError::FileSystem(format!(
				"Failed to write temporary plist file: {}",

				e
			))
		})?;

		// Atomic rename
		#[cfg(unix)]
		fs::rename(&TempPath, &ServiceFilePath).map_err(|e| {
			let _ = fs::remove_file(&TempPath);

			AirError::FileSystem(format!("Failed to rename plist file: {}", e))
		})?;

		#[cfg(not(unix))]
		fs::rename(&TempPath, &ServiceFilePath).map_err(|e| {
			let _ = fs::remove_file(&TempPath);

			AirError::FileSystem(format!("Failed to rename plist file: {}", e))
		})?;

		// Set proper permissions
		#[cfg(unix)]
		{
			use std::os::unix::fs::PermissionsExt;

			let perms = fs::Permissions::from_mode(0o644);

			fs::set_permissions(&ServiceFilePath, perms)
				.map_err(|e| {
					dev_log!(
						"daemon",

						"error: [Daemon] Failed to set plist file \
						 permissions: {}",
						e
					);
				})
				.ok();
		}

		dev_log!(
			"daemon",

			"[Daemon] Launchd service installed at {}",

			ServiceFilePath
		);

		// No need to load immediately - launchd will pick it up automatically
		// User can run: sudo launchctl load -w
		// /Library/LaunchDaemons/Air-daemon.plist

		Ok(())
	}

	/// Write the Windows service XML to
	/// `C:\ProgramData\Air\<ServiceName>.xml` and log the `sc` commands that
	/// would register it. No service is registered.
	///
	/// # Errors
	///
	/// Returns `AirError::Configuration` when the generated XML lacks
	/// `<service>`, and `FileSystem` when the directory, write or rename
	/// fails.
	#[cfg(target_os = "windows")]
	async fn InstallWindowsService(&self) -> Result<()> {
		let ServiceFileContent = self.GenerateWindowsService()?;

		let ServiceDir = "C:\\ProgramData\\Air";

		let ServiceFilePath =
			format!("{}\\{}.xml", ServiceDir, self.PlatformInfo.ServiceName);

		// Create directory if it doesn't exist
		fs::create_dir_all(&ServiceDir).map_err(|e| {
			AirError::FileSystem(format!(
				"Failed to create service directory: {}",

				e
			))
		})?;

		// Create temporary file for atomic write
		let TempPath = format!("{}.tmp", ServiceFilePath);

		// Validate service content
		A!(Guard(
			ServiceFileContent.contains("<service>"),

			AirError::Configuration(
				"Generated service file is invalid".to_string()
			)
		));

		// Write to temporary file first
		fs::write(&TempPath, &ServiceFileContent).map_err(|e| {
			AirError::FileSystem(format!(
				"Failed to write temporary service file: {}",

				e
			))
		})?;

		// Atomic rename
		fs::rename(&TempPath, &ServiceFilePath).map_err(|e| {
			let _ = fs::remove_file(&TempPath);

			AirError::FileSystem(format!(
				"Failed to rename service file: {}",

				e
			))
		})?;

		dev_log!(
			"daemon",

			"[Daemon] Windows service configuration written to {}",

			ServiceFilePath
		);

		dev_log!("daemon", "[Daemon] To register the service, run:");

		dev_log!(
			"daemon",

			"[Daemon]   sc create AirDaemon binPath= \"{}\" DisplayName= \
			 \"Air Daemon\"",
			std::env::current_exe()
				.unwrap_or_else(|_| "air.exe".into())
				.display()
		);

		dev_log!("daemon", "[Daemon]   sc config AirDaemon start= auto");

		dev_log!("daemon", "[Daemon]   sc start AirDaemon");

		Ok(())
	}

	/// Remove the service file for the detected platform.
	///
	/// # Errors
	///
	/// Returns `AirError::ServiceUnavailable` for `Unknown` or non-Windows
	/// `Windows`. A missing service file is logged, not an error.
	pub async fn UninstallService(&self) -> Result<()> {
		dev_log!("daemon", "[Daemon] Uninstalling system service...");

		match self.PlatformInfo.Platform {
			Platform::Linux => self.UninstallSystemdService().await,

			Platform::MacOS => self.UninstallLaunchdService().await,

			#[cfg(target_os = "windows")]
			Platform::Windows => self.UninstallWindowsService().await,

			#[cfg(not(target_os = "windows"))]
			Platform::Windows => {
				Err(AirError::ServiceUnavailable(
					"Windows service uninstallation not available on this \
					 platform"
						.to_string(),
				))
			},

			Platform::Unknown => {
				Err(AirError::ServiceUnavailable(
					"Unknown platform, cannot uninstall service".to_string(),
				))
			},
		}
	}

	/// Run `systemctl stop` and `systemctl disable` (failures ignored), remove
	/// the unit file when present and run `systemctl daemon-reload`.
	///
	/// # Errors
	///
	/// Never returns `Err` today; the `Result` is kept for the call site.
	async fn UninstallSystemdService(&self) -> Result<()> {
		let ServiceFilePath = format!(
			"/etc/systemd/system/{}.service",

			self.PlatformInfo.ServiceName
		);

		// Stop service first if running
		let _ = tokio::process::Command::new("systemctl")
			.args(["stop", &self.PlatformInfo.ServiceName])
			.output()
			.await;

		// Disable service
		let _ = tokio::process::Command::new("systemctl")
			.args(["disable", &self.PlatformInfo.ServiceName])
			.output()
			.await;

		// Remove service file
		if fs::remove_file(&ServiceFilePath).is_ok() {
			dev_log!("daemon", "[Daemon] Systemd service file removed");
		} else {
			dev_log!(
				"daemon",

				"warn: [Daemon] Service file {} not found",

				ServiceFilePath
			);
		}

		// Reload systemd
		let _ = tokio::process::Command::new("systemctl")
			.args(["daemon-reload"])
			.output()
			.await;

		dev_log!("daemon", "[Daemon] Systemd service uninstalled");

		Ok(())
	}

	/// Run `launchctl unload -w` (failure ignored) and remove the plist when
	/// present.
	///
	/// # Errors
	///
	/// Never returns `Err` today; the `Result` is kept for the call site.
	async fn UninstallLaunchdService(&self) -> Result<()> {
		let ServiceFilePath = format!(
			"/Library/LaunchDaemons/{}.plist",

			self.PlatformInfo.ServiceName
		);

		// Unload service first
		let _ = tokio::process::Command::new("launchctl")
			.args(["unload", "-w", &ServiceFilePath])
			.output()
			.await;

		// Remove service file
		if fs::remove_file(&ServiceFilePath).is_ok() {
			dev_log!("daemon", "[Daemon] Launchd service file removed");
		} else {
			dev_log!(
				"daemon",

				"warn: [Daemon] Service file {} not found",

				ServiceFilePath
			);
		}

		dev_log!("daemon", "[Daemon] Launchd service uninstalled");

		Ok(())
	}

	/// Remove the Windows service XML and log the `sc stop` and `sc delete`
	/// commands that would unregister it.
	///
	/// # Errors
	///
	/// Never returns `Err` today; the `Result` is kept for the call site.
	#[cfg(target_os = "windows")]
	async fn UninstallWindowsService(&self) -> Result<()> {
		let ServiceFilePath = format!(
			"C:\\ProgramData\\Air\\{}.xml",

			self.PlatformInfo.ServiceName
		);

		// Remove the configuration file
		if fs::remove_file(&ServiceFilePath).is_ok() {
			dev_log!(
				"daemon",

				"[Daemon] Windows service configuration removed"
			);
		} else {
			dev_log!(
				"daemon",

				"warn: [Daemon] Service file {} not found",

				ServiceFilePath
			);
		}

		dev_log!("daemon", "[Daemon] To unregister the service, run:");

		dev_log!("daemon", "[Daemon]   sc stop AirDaemon");

		dev_log!("daemon", "[Daemon]   sc delete AirDaemon");

		Ok(())
	}
}
