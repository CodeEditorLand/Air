//! # LibraryAir::Plugins::Runtime::PluginSandbox: OS-level plugin sandbox
//!
//! ## Contract
//!
//! - `Prepare::Fn(<Main>, &Config) -> Result<Hosted::Process::Specification>`:
//!   builds the Hosted process specification that spawns a plugin's `main`
//!   entry with the sandbox policy fields for the host OS; a disabled config
//!   yields the Hosted defaults with no sandbox limits. On Unix an enabled
//!   config sets `Process_Group` (the Hosted command builder starts the child
//!   with `process_group(0)`), `Memory_Limit_Bytes` from `MaxMemoryMb`
//!   (`RLIMIT_AS` in the child before exec) and, on Linux/Android,
//!   `Parent_Death_Signal` (`PR_SET_PDEATHSIG(SIGKILL)`). On macOS an enabled
//!   config sets `Sandbox_Profile` so the Hosted command builder wraps the
//!   entry in `/usr/bin/sandbox-exec -p <profile> <main>` with the profile from
//!   `Policy::MacosProfile`. Windows applies no pre-spawn limits (the Job
//!   Object is attached after `CreateProcess`).
//! - `Attach::Fn(&Child, &Config) -> Result<Option<Arc<Guard>>>`: attaches the
//!   post-spawn sandbox to a `Hosted::Process::Child`. On Windows an enabled
//!   config creates a Job Object configured from `Policy::WindowsLimits`
//!   (memory caps, CPU rate control, kill-on-job-close,
//!   die-on-unhandled-exception, breakaway disallowed) and assigns the child
//!   process handle (`Child::Raw_Handle`) to it. On Unix it records
//!   `Child::PID()` as the process-group token. On other targets an enabled
//!   config is refused. A disabled config returns `Ok(None)`.
//! - `Guard::Terminate(&self) -> Result<()>`: Windows calls
//!   `TerminateJobObject` (every process in the job dies); Unix sends `SIGKILL`
//!   to the child's process group. `LoadedPlugin::Spawn` arms a host timer for
//!   `TimeoutSecs` that calls `Terminate` while the guard is still live, and
//!   `LoadedPlugin::Stop` terminates the guard before killing and reaping the
//!   direct child.
//! - `Guard` is `Windows::PluginSandboxWindows` on Windows,
//!   `Unix::PluginSandboxUnix` on Unix and
//!   `Unsupported::PluginSandboxUnsupported` elsewhere.
//!
//! ## What is actually enforced
//!
//! - Windows (Job Objects, raw `kernel32` imports because the `windows` crate
//!   dependency in `Element/Air/Cargo.toml` enables only
//!   `Win32_Storage_FileSystem`): `MaxMemoryMb` caps per-process and job-wide
//!   committed memory (`JOB_OBJECT_LIMIT_PROCESS_MEMORY` +
//!   `JOB_OBJECT_LIMIT_JOB_MEMORY`); `MaxCPUPercent` is a hard CPU rate cap
//!   (`JobObjectCpuRateControlInformation`, hundredths of a percent of total
//!   processor capacity); `TimeoutSecs` terminates the whole job from a host
//!   timer; every process in the job dies when the job handle closes or the
//!   host exits (`KILL_ON_JOB_CLOSE`); child processes cannot break away
//!   because neither breakaway flag is set. If any Job Object call fails the
//!   child is killed and `Spawn` returns `AirError::Plugin`; a sandboxed plugin
//!   never runs unconfined on Windows.
//! - Linux/other Unix: `MaxMemoryMb` becomes `RLIMIT_AS` (address space, not
//!   resident memory) applied in the child before `exec`; `TimeoutSecs` and
//!   `Stop` kill the child's process group; `PR_SET_PDEATHSIG` kills the child
//!   when Air dies (Linux/Android). `MaxCPUPercent` is NOT enforced on Unix
//!   (`RLIMIT_CPU` is CPU time, not a rate).
//! - macOS: `sandbox-exec` profile with `(deny default)` enforces
//!   `NetworkAllowed` (no network rules unless allowed), `FilesystemAllowed`
//!   and `AllowedPaths` (reads limited to the entry, system libraries and
//!   `/dev/null`/`/dev/urandom`; writes only to `/dev/null` unless allowed;
//!   with `FilesystemAllowed` and an empty `AllowedPaths` file access is
//!   unrestricted; with non-empty `AllowedPaths` reads and writes are limited
//!   to those subpaths). `RLIMIT_AS` and process-group termination apply as on
//!   other Unix targets.
//!
//! ## Limits
//!
//! - Windows: `NetworkAllowed`, `FilesystemAllowed` and `AllowedPaths` are NOT
//!   enforced; Job Objects cannot restrict network or filesystem access (that
//!   would need an AppContainer or a filesystem filter driver). They remain
//!   advisory on Windows.
//! - Linux/BSD: `NetworkAllowed`, `FilesystemAllowed`, `AllowedPaths` and
//!   `MaxCPUPercent` are NOT enforced; no seccomp filter, cgroup or namespace
//!   is installed because the crate has no libseccomp/cgroup dependency. They
//!   remain advisory on Linux.
//! - macOS: the `sandbox-exec` branch is `cfg(target_os = "macos")` code that
//!   was not compiled or executed on the Windows host that authored it; the
//!   profile text is covered by pure tests but the real sandbox behaviour is
//!   unverified. `sandbox-exec` is deprecated by Apple and may be absent or
//!   restricted on future macOS releases; `Prepare` fails the spawn when the
//!   helper cannot start the profile. `MaxCPUPercent` is not enforced on macOS
//!   either.
//! - The Windows Job Object is assigned immediately after `CreateProcess`
//!   returns, so a plugin that spawns a grandchild in the first instructions of
//!   `main` could create that grandchild outside the job before assignment; the
//!   window is not closed with `CREATE_SUSPENDED` because the standard child
//!   handle API exposes no thread handle to resume.
//! - `MaxCPUPercent` on Windows is a rate cap for the whole job measured in
//!   hundredths of a percent of total processor capacity (10 % of a 16-core
//!   machine is 1.6 cores); the OS may reject rate control on unsupported
//!   configurations, in which case the spawn fails closed.
//! - Memory caps count committed memory (Windows Job Objects) or virtual
//!   address space (`RLIMIT_AS` on Unix), not resident set size.
//! - Sandbox permissions are separate from `PluginPermission` declarations: no
//!   per-permission host list is consulted here, and `System` and `Custom`
//!   permissions stay structural only.
//! - On Unix the guard stores the child pid; a timer that fires after the child
//!   exited and its pid was recycled could signal an unrelated process group.
//!   The guard is cleared when `GetState`/`Spawn`/`Stop` observes the exit, so
//!   the exposure is the interval between an unobserved exit and the timeout.

pub mod Policy;

pub mod Prepare;

pub mod Attach;

#[cfg(windows)]
pub mod Windows;

#[cfg(unix)]
pub mod Unix;

#[cfg(not(any(windows, unix)))]
pub mod Unsupported;

/// Platform guard for a sandboxed child: a Windows Job Object or a Unix
/// process-group token.
#[cfg(windows)]
pub type Guard = Windows::PluginSandboxWindows;

/// Platform guard for a sandboxed child: a Windows Job Object or a Unix
/// process-group token.
#[cfg(unix)]
pub type Guard = Unix::PluginSandboxUnix;

/// Platform guard for a sandboxed child: a placeholder on targets without an
/// implemented OS sandbox.
#[cfg(not(any(windows, unix)))]
pub type Guard = Unsupported::PluginSandboxUnsupported;
