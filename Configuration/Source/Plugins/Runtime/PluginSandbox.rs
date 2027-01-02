//! # LibraryAir::Plugins::Runtime::PluginSandbox: OS-level plugin sandbox policy mapped onto the Hosted process owners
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
//!   `Policy::MacosProfile`. An enabled config sets `Timeout` from
//!   `Policy::Timeout`, so the Hosted owned-lease watcher terminates the child
//!   after `TimeoutSecs`. Windows applies no pre-spawn limits.
//! - `Attach::Fn(&Config) -> Result<Option<Ownership::Limits::Struct>>`:
//!   pure policy mapping, with no OS calls, into
//!   `Hosted::Platform::Process::Ownership::Limits::Struct`. On Windows an
//!   enabled config maps
//!   `Policy::WindowsLimits` onto the Hosted owned-lease limits: committed
//!   memory caps per process and job-wide, hard CPU rate control,
//!   die-on-unhandled-exception and kill-on-job-close, breakaway disallowed.
//!   `LoadedPlugin::Spawn` sets them on
//!   `Hosted::Process::Specification::Ownership_Limits`, so the one Hosted
//!   owned lease creates, configures and assigns the plugin child's Job Object
//!   at spawn. On Unix the limits live on the Hosted specification (`Prepare`)
//!   and the Hosted owned lease kills the process group, so there are no extra
//!   lease limits (`Ok(None)`). On other targets an enabled config is refused.
//!   A disabled config returns `Ok(None)`.
//! - `Guard` is retired: the Hosted owned lease is the one guard. There is no
//!   private Job Object, `kernel32` import or process-group kill in Air.
//!   `LoadedPlugin::Spawn` spawns through `Hosted::Process::Spawn::Live` under
//!   an owned lease and `LoadedPlugin::Stop` calls
//!   `Hosted::Process::Child::Terminate` and `Wait`, which closes the Windows
//!   job (killing every process in it) or terminates the Unix process group and
//!   reaps the direct child.
//! - Windows (Hosted Job Object limits): `MaxMemoryMb` caps per-process and
//!   job-wide committed memory (`JOB_OBJECT_LIMIT_PROCESS_MEMORY` +
//!   `JOB_OBJECT_LIMIT_JOB_MEMORY`); `MaxCPUPercent` is a hard CPU rate cap
//!   (`JobObjectCpuRateControlInformation`, hundredths of a percent of total
//!   processor capacity); `TimeoutSecs` terminates the whole tree through the
//!   Hosted lease watcher; every process in the job dies when the job handle
//!   closes or the host exits (`KILL_ON_JOB_CLOSE`) and on an unhandled
//!   exception (`DIE_ON_UNHANDLED_EXCEPTION`); child processes cannot break
//!   away because neither breakaway flag is set. If any Hosted job call fails
//!   the Hosted owner kills and reaps the child and the spawn returns
//!   `AirError::Plugin`; a sandboxed plugin never runs unconfined on Windows.
//! - Linux/other Unix: `MaxMemoryMb` becomes `RLIMIT_AS` (address space, not
//!   resident memory) applied by the Hosted command builder before `exec`;
//!   `TimeoutSecs` and `Stop` kill the child's process group through the Hosted
//!   owned lease; `PR_SET_PDEATHSIG` kills the child when Air dies
//!   (Linux/Android). `MaxCPUPercent` is NOT enforced on Unix (`RLIMIT_CPU` is
//!   CPU time, not a rate).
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
//! - The Hosted owned lease is attached immediately after `CreateProcess`
//!   returns, so a plugin that spawns a grandchild in the first instructions of
//!   `main` could create that grandchild outside the job before assignment; the
//!   window is not closed with `CREATE_SUSPENDED` because the standard child
//!   handle API exposes no thread handle to resume.
//! - `MaxCPUPercent` on Windows is a rate cap for the whole job measured in
//!   hundredths of a percent of total processor capacity (10 % of a 16-core
//!   machine is 1.6 cores); the OS may reject rate control on unsupported
//!   configurations, in which case the Hosted lease attachment fails closed and
//!   the spawn fails.
//! - Memory caps count committed memory (Windows Job Objects) or virtual
//!   address space (`RLIMIT_AS` on Unix), not resident set size.
//! - Sandbox permissions are separate from `PluginPermission` declarations: no
//!   per-permission host list is consulted here, and `System` and `Custom`
//!   permissions stay structural only.
//! - Timeout termination runs on the Hosted owned-lease watcher, which holds
//!   the named lease for the child lifetime and releases it by PID; releasing
//!   a lease whose child exited unobserved follows the Hosted tree-kill limits
//!   in `Hosted::Process::Child`.

pub mod Policy;

pub mod Prepare;

pub mod Attach;
