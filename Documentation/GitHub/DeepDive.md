# [`Air`][Air] 🪁 - Deep Dive

This document is the technical deep dive for the [`Air`][Air] 🪁 background
daemon within the [**Land**][Land] 🏞️ ecosystem. [**Air**][Air] 🪁 runs as a
persistent sidecar process alongside [**Mountain**][Mountain] ⛰️, offloading
resource-intensive operations so the editor remains responsive.

Everything below is checked against the crate's own `Configuration/Source/`
tree. Where a module is named, it exists; where a behaviour is described, it is
the behaviour the code implements.

---

## Table of Contents 📑

1. [Overview](#overview)
2. [Process Model](#process-model)
3. [Key Modules](#key-modules)
4. [Core Subsystems](#core-subsystems)
5. [Data Flow](#data-flow)
6. [Integration Points](#integration-points)
7. [Configuration](#configuration)
8. [Related Documentation](#related-documentation)

---

## Overview 📋

[**Air**][Air] 🪁 is a standalone `Rust` daemon structured around a central
[`Vine`][Vine] 🌿 `gRPC` server that receives task delegation from
[**Mountain**][Mountain] ⛰️. Internal modules handle distinct responsibilities:
updates, downloads, authentication, indexing, health, configuration, plugins,
resilience, security and observability.

| Item          | Value                                                                                                 |
| ------------- | ----------------------------------------------------------------------------------------------------- |
| Library       | `LibraryAir` at `Configuration/Source/Library.rs`                                                     |
| Binary        | [`Air`][Air] 🪁 at `Configuration/Source/Binary.rs`                                                   |
| Wire contract | `Proto/Air.proto`; one service, `AirService`, with 17 RPCs                                            |
| Default bind  | `[::1]:50053`; [`Cocoon`][Cocoon] 🦋 uses `[::1]:50052` and [`Mountain`][Mountain] ⛰️ uses `50051`    |
| Runtime       | one process, one `Tokio` runtime                                                                      |
| Build         | `Configuration/Build.rs` compiles the proto into Cargo's OUT_DIR as air.rs                            |
| Features      | none by default; optional `appimage`, `deb`, `rpm`, `MistDNS` and `ReactorIndexing`                   |
| Assembly      | `Configuration/Source/Assembly.rs`: eight materials, requires `clock` and `socket`, provides `daemon` |
| Boundary      | `Configuration/Source/Boundary.rs`: product-plane gate delegated to `Common::Boundary`                |
| Tests         | `Test/Assembly.rs`, `Test/Boundary.rs` and in-crate `#[cfg(test)]` modules                            |

The crate root exports the build and protocol constants used across the daemon:
`Version` (from `CARGO_PKG_VERSION`), `DefaultConfigFile` (`Air.toml`),
`DefaultBindAddress` (`[::1]:50053`) and `ProtocolVersion` (`1`). It also owns
`AirError`, the `Result<T>` alias and the inline `Utility` helpers for request
ids, timestamps, path and URL validation, log sanitisation, backoff, byte
formatting and duration parsing.

---

## Process Model 🪁

[`Air`][Air] 🪁 is one process with one `Tokio` runtime. The entry point runs
the daemon on the runtime and flushes the logger on the way out. Nothing in the
daemon assumes a second instance exists.

**`Configuration/Source/Binary.rs`**

```rust
#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let Outcome = Support::Daemon::RunDaemon::Fn().await;

    LibraryAir::Logging::ContextLogger::Context::ShutdownLogger::Fn();

    Outcome
}
```

`RunDaemon` in `Configuration/Source/Binary/Support/Daemon/RunDaemon.rs` owns
the boot order. The supervision helpers that `RunDaemon` drives live one
directory down, in `Configuration/Source/Binary/Support/`:

- `Configuration/Source/Binary/Support/Daemon/WaitForShutdownSignal.rs` - awaits
  the platform termination signal and releases the runtime.
- `Configuration/Source/Binary/Support/Daemon/ValidateEnvironment.rs` - checks
  the environment before startup.
- `Configuration/Source/Binary/Support/Daemon/ValidateConfiguration.rs` - checks
  critical configuration values.
- `Configuration/Source/Binary/Support/Address/ResolveBindAddress.rs` - resolves
  the bind address before the server is built.
- `Configuration/Source/Binary/Support/Address/ResolveDaemonAddress.rs` -
  resolves the daemon address for CLI commands.
- `Configuration/Source/Binary/Support/State/WriteDaemonState.rs` - publishes
  the bind address and config path for CLI invocations.

### Startup Sequence 🚀

`RunDaemon` is the only place where startup order is decided. It is split by
concern rather than by phase, so each step is independently testable.

| Step       | Path                                                                                                                                          | Detail                                                                                                                                                                                                                                           |
| ---------- | --------------------------------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| Telemetry  | `Common::Telemetry`                                                                                                                           | `Common::Telemetry::Initialize::Fn(Common::Telemetry::Tier::TelemetryTelemetryTier::Air)` brings up shared OTLP telemetry; it is a no-op in release builds and when capture is off                                                               |
| Arguments  | `Configuration/Source/CLI/`                                                                                                                   | `Root::CLIRootRow::parse` parses the verb; `Run::Fn` maps it to daemon options or a command. Commands initialize environment-only logging, execute and exit                                                                                      |
| Validate   | `Configuration/Source/Binary/Support/Daemon/`                                                                                                 | `ValidateEnvironment` rejects an empty `HOME` when set and requires a writable temp directory; `ValidateConfiguration` logs its checks                                                                                                           |
| Observe    | `Configuration/Source/Metrics/`, `Configuration/Source/Tracing/`                                                                              | `GetMetrics::Initialize::Fn` and `TraceGenerator::Initialize::Fn(None)`; both are non-fatal on error                                                                                                                                             |
| Configure  | `Configuration/Source/Configuration/`                                                                                                         | `ConfigurationManager::New::Fn` then `LoadConfiguration` under a 10-second timeout; schema and value validation follow                                                                                                                           |
| Logging    | `Configuration/Source/Binary/Support/Logging/`                                                                                                | `InitializeLoggingWithConfig` resolves the log file, JSON mode, level and rotation; `SetConsoleEnabled` applies `Logging.ConsoleEnabled`                                                                                                         |
| Lock       | `Configuration/Source/Daemon/`                                                                                                                | `DaemonManager::New(None)` then `AcquireLock` under a 5-second timeout; a second daemon refuses with an error                                                                                                                                    |
| Health     | `Configuration/Source/HealthCheck/`                                                                                                           | `HealthCheckManager::new(None)` is created before state and attached after state exists                                                                                                                                                          |
| State      | `Configuration/Source/ApplicationState/`                                                                                                      | `ApplicationState::ApplicationStateApplicationState::New` under a 10-second timeout; `SetConfigurationPath` records the explicit `--Config` path; `AttachApplicationState` wires probes                                                          |
| Hot reload | `Configuration/Source/Configuration/HotReload/`                                                                                               | `ConfigHotReload::New` hashes the initial config, `EnableFileWatching` watches the file, `SubscribeChanges` feeds the apply task                                                                                                                 |
| Services   | `Configuration/Source/Authentication/`, `Configuration/Source/Updates/`, `Configuration/Source/Downloader/`, `Configuration/Source/Indexing/` | `AuthenticationService::New`, `UpdateManager::new`, `DownloadManager::new` and `FileIndexer::New`, each under a 10-second timeout                                                                                                                |
| Health reg | `Configuration/Source/HealthCheck/`                                                                                                           | `authentication`, `updates`, `downloader` and `indexing` are registered as `Functional`; `grpc` as `Responsive`; `connections` as `Alive`                                                                                                        |
| Bind       | `Configuration/Source/Vine/`                                                                                                                  | `--Bind`, then `gRPC.BindAddress`, then `DefaultBindAddress`; `Vine::Route::Guard::Assert_Bind::Fn` checks the route policy; `SessionToken`, `SessionInterceptor` and optional `ServerTLSFromEnv` are created; `SpawnBindTaskWithShutdown` binds |
| Monitors   | `RunDaemon`                                                                                                                                   | Connection monitor every 60 seconds, health monitor every 30 seconds, service background tasks and `WriteDaemonState`                                                                                                                            |
| Shutdown   | `RunDaemon`                                                                                                                                   | Wait for SIGINT/SIGTERM or a restart request; stop the server with a 30-second timeout; abort background tasks with a 10-second timeout; stop services; log stats; release the lock; remove the state file; relaunch on a restart request        |

> [!NOTE]
>
> `RunDaemon` orders the steps by dependency, not by directory name: nothing can
> start before the configuration is loaded and the shared state exists.
> `RunDaemon` is the single coordinator.

### Shutdown and Restart 🛑

`RunDaemon` selects between `WaitForShutdownSignal()` and
`AppState.WaitForRestartRequest()`. The server shutdown signal is sent over a
oneshot channel; the server task is awaited with a 30-second timeout. Background
tasks are stopped with a 10-second timeout, then `AuthenticationService`,
`UpdateManager` and `DownloadManager` stop their own background tasks. The
daemon logs final request, metric, resource and health statistics, releases the
PID lock and removes the state file.

A restart request causes `RunDaemon` to spawn the same executable with the same
arguments after shutdown. The `Restart` RPC has two paths:

- An empty `service` field calls `AppState.RequestRestart()`, which makes
  `RunDaemon` shut down and relaunch.
- A named `service` restarts in place: `authentication`, `updates` and
  `downloader` stop and restart their background task; `indexing` calls
  `FileIndexer.RecoverFromCorruption()`; an unknown name is refused with
  `success: false` and a message listing the restartable services.

A hot-reloaded `gRPC.BindAddress` change is stored and calls
`AppState.RequestRestart()` so the [`Vine`][Vine] 🌿 server rebinds. The
relaunch reuses the original arguments, so an explicit `--Bind` still wins.

---

## Key Modules 🗺️

Each row is a directory or file that exists at the root of
`Configuration/Source/`.

| Path                                       | Description                                                                        |
| ------------------------------------------ | ---------------------------------------------------------------------------------- |
| `Configuration/Source/Binary.rs`           | Binary entry point; runs `RunDaemon` and shuts the logger down                     |
| `Configuration/Source/Binary/`             | Boot support: address, CLI, daemon, log, logging, metrics export and state helpers |
| `Configuration/Source/Library.rs`          | Crate root: module tree, constants, `AirError`, `Result`, `Utility`                |
| `Configuration/Source/Assembly.rs`         | Element assembly declaration                                                       |
| `Configuration/Source/Boundary.rs`         | Product-plane boundary gate                                                        |
| `Configuration/Source/Template.rs`         | Local `C` lexeme                                                                   |
| `Configuration/Source/ApplicationState.rs` | Module root for shared daemon state                                                |
| `Configuration/Source/Authentication.rs`   | Module root for sessions, credentials and keys                                     |
| `Configuration/Source/CLI.rs`              | Module root for the verb surface, dispatch and output formatting                   |
| `Configuration/Source/Client.rs`           | Module root for the gRPC client and provider                                       |
| `Configuration/Source/Configuration.rs`    | Module root for TOML configuration, schema validation and hot reload               |
| `Configuration/Source/Daemon.rs`           | Module root for PID-file lifecycle and platform service files                      |
| `Configuration/Source/DevLog.rs`           | Tag-filtered development logging, `otel_span!`, `NowNano` and console gate         |
| `Configuration/Source/Downloader.rs`       | Module root for the download queue, chunks, retries and rate limit                 |
| `Configuration/Source/HealthCheck.rs`      | Module root for probes, history, degradation levels and recovery                   |
| `Configuration/Source/HTTP.rs`             | Module root for secured HTTP clients and optional [`Mist`][Mist] 🌫️ DNS            |
| `Configuration/Source/Indexing.rs`         | Module root for file indexing, symbols, scanning, storage and search               |
| `Configuration/Source/Logging.rs`          | Module root for the context logger, rotation and sensitive-data filtering          |
| `Configuration/Source/Metrics.rs`          | Module root for process-wide counters and Prometheus text export                   |
| `Configuration/Source/Plugins.rs`          | Module root for plugin contract, model and runtime                                 |
| `Configuration/Source/Resilience.rs`       | Module root for retry, circuit breaker, bulkhead and timeout                       |
| `Configuration/Source/Security.rs`         | Module root for rate limiting, checksum verification, secure storage and audit     |
| `Configuration/Source/Tracing.rs`          | Module root for the in-memory span store, sampling and propagation                 |
| `Configuration/Source/Updates.rs`          | Module root for update lifecycle, checksums, platform packages and rollback        |
| `Configuration/Source/Vine.rs`             | Module root for generated bindings, server and error aliases                       |

---

## Core Subsystems 🧱

### Shared Daemon State 🧠

`Configuration/Source/ApplicationState/ApplicationState.rs` holds everything the
services need to agree on: who is connected, which service is up, what each
in-flight request is doing, and what the process is consuming. It is one
`Struct` behind async locks, constructed once from the loaded configuration and
shared by `Arc`.

**`Configuration/Source/ApplicationState/ApplicationState.rs`**

```rust
pub struct Struct {
    pub Configuration: Arc<RwLock<AirConfig>>,
    pub ConfigurationPath: Arc<RwLock<Option<String>>>,
    pub BindAddress: Arc<RwLock<String>>,
    pub ServiceStatus: Arc<BBTreeMap<String, ServiceStatus>>,
    pub ActiveRequest: Arc<BBTreeMap<String, RequestStatusRow>>,
    pub Metrics: Arc<RwLock<PerformanceMetrics>>,
    pub Resources: Arc<RwLock<ResourceUsage>>,
    pub Connection: Arc<BBTreeMap<String, ConnectionInfo>>,
}
```

Connections are registered on arrival and reaped by timeout, so a
[`Mountain`][Mountain] ⛰️ that dies without closing its channel does not leak a
slot. `RegisterConnection` refuses empty IDs, protocol version 0, duplicate
connection IDs and more than 10 [`Mountain`][Mountain] ⛰️ connections per
client. `CleanupStaleConnections` removes entries older than the supplied
timeout; the connection monitor calls it with 300 seconds every minute.

Supporting types in the same directory keep that state described rather than
implied: `ConnectionInfo`, `ConnectionType`, `ConnectionHealthReport`,
`ServiceStatus`, `RequestState`, `RequestStatusRow`, `PerformanceMetrics` and
`ResourceUsage`. `RequestStatusRow` is the canonical Container row alias (Kind
`AirRequestStatus`, `NoticeID = RequestID`, columns `RequestID`, `Service`,
`StartedAt`, `Status`, `Progress`); the `ActiveRequest` map holds Container
rows. `ConnectionType` has `MountainMain`, `MountainWorker`,
[`Cocoon`][Cocoon] 🦋, [`Wind`][Wind] 🍃 and `External`. `ServiceStatus` has
`Starting`, `Running`, `Stopping`, `Stopped` and `Error(String)`.

`ApplicationState::New` seeds zeroed metrics and resources, empty maps and the
six service names in `Starting` state. `UpdateConfiguration` validates the
patched configuration through `ConfigurationManager::ImportFromJSON`, persists
it through `ConfigurationManager::SaveConfiguration` and swaps the live
configuration; `ReplaceConfiguration` validates a hot-reloaded configuration and
swaps it without writing the file. `SetResourceLimits` stores the caps and
`CheckResourceLimits` compares them with the last sampled usage; no background
task enforces them. `UpdateResourceUsage` samples memory and CPU only (the CPU
sample sleeps one second) and leaves disk and network figures unchanged.

> [!NOTE]
>
> `ServiceStatus::Error` carries a `String`, so a failed service reports why it
> failed rather than only that it did. `GetNextMountainConnection` returns the
> first active [`Mountain`][Mountain] ⛰️ entry, not a round-robin choice. A
> reader scanning one map sees a consistent map, not a snapshot across maps.

### File Indexing 🔎

`Configuration/Source/Indexing/` is the largest subsystem and the clearest
example of [`Air`][Air] 🪁's reason to exist: walking a workspace and extracting
symbols is exactly the work that must not happen on the editor's thread.
`FileIndexer` is the facade; the pipeline behind it is split one stage per
directory.

**`Configuration/Source/Indexing/FileIndexer/FileIndexer.rs`**

```rust
pub struct Struct {
    pub AppState: Arc<crate::ApplicationState::ApplicationState::ApplicationStateApplicationState>,
    pub file_index: Arc<RwLock<FileIndex>>,
    pub index_directory: PathBuf,
    pub file_watcher: Arc<Mutex<Option<notify::RecommendedWatcher>>>,
    pub indexing_semaphore: Arc<tokio::sync::Semaphore>,
    pub corruption_detected: Arc<AtomicBool>,
}
```

- `Configuration/Source/Indexing/Scan/` - recursive directory traversal and
  per-file admission, with default exclude patterns. `ScanDirectory` is `async`
  and has a parallel sibling, `ScanDirectoriesParallel`, for multi-root
  workspaces.
- `Configuration/Source/Indexing/Process/` - content detection, encoding and
  MIME detection, tokenisation and symbol extraction, grouped and sorted for
  consumers.
- `Configuration/Source/Indexing/Language/` - per-language parsers for `Rust`
  and `TypeScript`.
- `Configuration/Source/Indexing/State/` - constructs and mutates the in-memory
  `FileIndex` (`FileIndex`, `FileMetadata`, `SymbolInfo`, `SymbolLocation`).
- `Configuration/Source/Indexing/Store/` - persists, reloads and queries the
  index across `Literal`, `Regex`, `Fuzzy` and `Exact` search modes.
- `Configuration/Source/Indexing/Watch/` - translates `notify` events into
  debounced changes, with path filters and change types.
- `Configuration/Source/Indexing/Background/` - owns the watcher, the debounce
  processor and the periodic re-index task.

`FileIndexer::New` expands and creates the index directory, loads or creates the
index, verifies consistency and marks the `indexing` service running. The index
is persisted as a file_index.json inside the index directory.
`FileIndexer::IndexDirectory` scans with `ScanDirectoriesParallel`, indexes
files in parallel under `MaxParallelIndexing`, records metadata and symbols,
removes deleted files, updates metadata, saves the index and returns counters.
`SearchFiles` delegates to `QueryIndexSearch` under a read lock;
`SearchSymbols`, `GetFileInfo`, `GetFileSymbols`, `GetIndexStatistics` and
`RecoverFromCorruption` complete the facade.

**`Configuration/Source/Indexing/Store/QueryIndex/Max/QueryIndexSearch.rs`**

```rust
pub async fn Fn(
    index: &FileIndex,
    query: SearchQuery,
    path_filter: Option<String>,
    language_filter: Option<String>,
) -> Result<PaginatedSearchResults>
```

One entry point per stage: scan discovers, the language parser extracts, the
store answers.

> [!IMPORTANT]
>
> `RunDaemon` initializes `FileIndexer` but does not start the
> `Configuration/Source/Indexing/Background/` tasks. The index is populated on
> demand through the `IndexFiles` RPC and persisted. `StartAll` starts the file
> watcher, the debounce processor and the periodic re-index task when a caller
> invokes it; `StartBackgroundTasks` refuses when `Indexing.Enabled` is false,
> and `StopBackgroundTasks` only logs. The debounce processor drains changes
> every 100 ms with a 500 ms age cutoff. The corruption flag is only cleared,
> never set, so the corruption-skip paths are dormant.

### Plugin Runtime 🧩

`Configuration/Source/Plugins/` lets the daemon be extended without rebuilding
it. `PluginManager` in `Configuration/Source/Plugins/Runtime/PluginManager.rs`
discovers manifests, validates metadata and dependencies, checks version
compatibility, and then drives each plugin through load, start, stop and unload.

**`Configuration/Source/Plugins/Contract/Plugin.rs`**

```rust
#[async_trait]
pub trait Trait: PluginHooks + Send + Sync {
    fn metadata(&self) -> &PluginMetadata;

    fn permissions(&self) -> Vec<PluginPermission> { vec![] }

    async fn Message(
        &self,
        from: &str,
        _message: &PluginMessage,
    ) -> Result<PluginMessage> {
        Err(AirError::Plugin(format!(
            "Trait {} does not handle messages",
            from
        )))
    }

    fn HasCapability(&self, _capability: &str) -> bool { false }

    fn HasPermission(&self, _permission: &PluginPermission) -> bool { false }
}
```

The `Plugin` trait extends `PluginHooks` and adds metadata, sandbox
configuration, permissions, message handling, state and capability checks. Its
defaults are closed: `permissions` returns an empty vector, `HasCapability` and
`HasPermission` return `false`, and `Message` returns an error naming the sender
unless a plugin overrides it. `PluginHooks` has `OnLoad`, `OnStart`, `OnStop`,
`OnUnload` and `OnConfigChanged`, each defaulting to `Ok(())`.

`PluginLoader` in `Configuration/Source/Plugins/Runtime/PluginLoader.rs`
discovers a plugin.json manifest under its plugin paths and loads a
`LoadedPlugin`. Native executable entries (a Windows .exe or a Unix file with an
execute bit) run as child processes with `AIR_PLUGIN_ID` and
`AIR_PLUGIN_MANIFEST` in the environment and captured stdout/stderr tails.
JavaScript/TypeScript entries, `.wasm` modules, batch files and other
non-executable entries are manifest-only, and their lifecycle hooks refuse
explicitly because [`Air`][Air] 🪁 has no script or WASM plugin runtime. A
spawned plugin is not OS-sandboxed: `PluginSandboxConfig` is stored and
reported, but no memory, CPU, network or filesystem limit is applied.

Crash detection is pull-based through `GetState` or the next `OnLoad`/`OnStart`.

Sandboxing (`PluginSandboxManager`), permissions (`PluginPermission`),
capabilities (`PluginCapability`) and inter-plugin messaging (`EventBus`,
`PluginMessage`) are each their own file in that directory.

> [!WARNING]
>
> Permissions are not enforced: `ValidateCapabilitiesAndPermissions` only logs
> warnings and returns `Ok(())`, and `CheckInterPluginPermission` always returns
> `true`. The sandbox flag selects a stored `PluginSandboxConfig` and a log
> line; no isolation is applied.

### Client Surface 🔌

`Configuration/Source/Client/` is the other side of the wire, shipped inside
[`Air`][Air] 🪁 so that CLI commands, scripts and integration tests all speak to
the daemon through one maintained wrapper rather than through raw generated
stubs.

- `Configuration/Source/Client/AirClient/` - the low-level wrapper, with `Core`,
  `DTO`, `RPC`, `DefaultAirServerAddress` and `IntoRequestExt` children. Clones
  share one `Arc<Mutex<AirServiceClient<Channel>>>` channel. There is no
  reconnect or retry.
- `Configuration/Source/Client/AirServiceProvider/` - the high-level surface,
  adding request-id generation through `Utility::GenerateRequestID` and
  per-domain methods for `Auth`, `Updates`, `Downloads`, `Indexing`, `Status`
  and `Configuration`.

**`Configuration/Source/Client/AirClient/DefaultAirServerAddress.rs`**

```rust
pub const Const:&str = "[::1]:50053";
```

`AirServiceProvider::CheckForUpdates` returns `Ok(Some(info))` when an update is
offered and `Ok(None)` when the daemon reports no update. A malformed address is
`AirError::Validation`; a failed connection is `AirError::Network`. Both layers
are cheap to clone; the interior mutex serialises concurrent calls over the one
channel.

> [!NOTE]
>
> [`Air`][Air] 🪁 does not ship a [`Mountain`][Mountain] ⛰️ client module. It is
> the server that [`Mountain`][Mountain] ⛰️ calls; its outbound network access
> is HTTP through `Configuration/Source/HTTP.rs`.

### [`Vine`][Vine] 🌿 Server

`Configuration/Source/Vine/` is [`Air`][Air] 🪁's side of the bus. It hosts the
service on the configured address and wires the shared `ApplicationState` into
the generated traits.

- `Configuration/Source/Vine/Server/` - `AirVinegRPCService`, the implementation
  of every RPC [`Air`][Air] 🪁 answers, plus `ConnectionMetadata`,
  `MatchURLScheme`, `CalculateChunkChecksum` and `CalculateFileChecksum`.
- `Configuration/Source/Vine/Generated.rs` - includes the generated air.rs from
  Cargo's OUT_DIR as `Vine::Generated::air`.
- `Configuration/Source/Vine/Error.rs` - `Result<T>` and `AirCompat`
  constructors that build `VineError` variants with transport, serialization,
  auth, authz, timeout, not-connected and internal prefixes.

**`Configuration/Source/Vine/Server/AirVinegRPCService.rs`**

```rust
pub struct Struct {
    AppState: Arc<crate::ApplicationState::ApplicationState::ApplicationStateApplicationState>,
    AuthService: Arc<AuthenticationService>,
    UpdateManager: Arc<UpdateManager>,
    DownloadManager: Arc<DownloadManager>,
    FileIndexer: Arc<FileIndexer>,
    ActiveConnections: Arc<BBTreeMap<String, ConnectionMetadata>>,
}
```

The service struct is the single implementation point: the generated trait is
implemented in
`Configuration/Source/Vine/Server/AirVinegRPCService/New/ImplAirService/AirService.rs`,
which delegates each RPC to its leaf under
`Configuration/Source/Vine/Server/AirVinegRPCService/New/ImplAirService/`
(`Authentication`, `Configuration`, `Download`, `Indexing`, `Monitoring`,
`Updates`).

| RPC                   | Handler path                                                                                                                                        |
| --------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------- |
| `Authenticate`        | `AuthService.AuthenticateUser`; the only RPC that calls `TrackConnection`                                                                           |
| `CheckForUpdates`     | `UpdateManager.CheckForUpdates`                                                                                                                     |
| `DownloadUpdate`      | `DownloadManager.DownloadFile` with the request URL, destination and checksum                                                                       |
| `ApplyUpdate`         | Validates the staged file, prepares a rollback marker, calls `UpdateManager.VerifyUpdate(path, None)`, returns and triggers graceful shutdown       |
| `DownloadFile`        | `DownloadManager.DownloadFile` through `DownloadFileWithRetry`                                                                                      |
| `DownloadStream`      | Range-validated stream; flushes 8 MiB chunks and reports errors in `DownloadStreamResponse.error`                                                   |
| `IndexFiles`          | `FileIndexer.IndexDirectory`                                                                                                                        |
| `SearchFiles`         | `FileIndexer.SearchFiles`                                                                                                                           |
| `GetFileInfo`         | Filesystem metadata, MIME detection and a SHA-256 checksum in the handler; it does not read the index                                               |
| `GetStatus`           | `ApplicationState.GetMetrics` and `GetResourceUsage`                                                                                                |
| `HealthCheck`         | Replies `healthy: true` with a timestamp; it does not consult `HealthCheckManager`                                                                  |
| `GetMetrics`          | `ApplicationState.GetMetrics`; `performance` and `requests` metric types                                                                            |
| `GetResourceUsage`    | `ApplicationState.GetResourceUsage`                                                                                                                 |
| `SetResourceLimits`   | `ApplicationState.SetResourceLimits`                                                                                                                |
| `GetConfiguration`    | `ApplicationState.GetConfiguration`; serves the `grpc`, `authentication`, `updates`, `downloader`, `indexing`, `logging` and `performance` sections |
| `UpdateConfiguration` | `ApplicationState.UpdateConfiguration`                                                                                                              |
| `Restart`             | `ApplicationState.RequestRestart` for an empty service; named services restart in place; unknown names are refused                                  |

> [!NOTE]
>
> `ValidateProtocolVersion` is defined but no RPC calls it, so a newer client
> protocol version is not rejected. `get_configuration` returns only
> `_grpc_enabled = "true"` for an empty or unknown section, not every section.
> `update_configuration` accepts the same section names plus an empty string.
> `download_stream` flushes buffered chunks once they reach 8 MiB and reports
> stream failures in the response `error` field instead of a stream `Status`.
> `PerformRollback` validates and removes the rollback marker only; it restores
> no binaries or configuration.

### Daemon Supervision 🛡️

`Configuration/Source/Daemon/` owns single-instance behaviour and OS
integration. `DaemonManager` in `Configuration/Source/Daemon/DaemonManager.rs`
holds a PID-file lock, reports status, and can generate and install a platform
service unit.

**`Configuration/Source/Daemon/DaemonManager.rs`**

```rust
pub struct Struct {
    PIDFilePath: PathBuf,
    IsRunning: Arc<AtomicBool>,
    PlatformInfo: PlatformInfo,
    PIDLock: Arc<Mutex<()>>,
    PIDChecksum: Arc<Mutex<Option<String>>>,
    ShutdownRequested: Arc<AtomicBool>,
}
```

`AcquireLock` refuses when a shutdown was requested or a PID file names a live
[`Air`][Air] 🪁 process; otherwise it writes
`<pid>|<timestamp>|CHECKSUM:<sha256>` to a temp sibling and renames it to the
PID file. `IsAlreadyRunning` reads the PID file, treats a malformed file as
stale, cleans a stale file and reports whether the PID names a live
[`Air`][Air] 🪁 process. `ReleaseLock` clears the flag and checksum, then
removes the PID file and any temp sibling. `GenerateServiceFile`,
`InstallService` and `UninstallService` produce a systemd unit, launchd plist or
Windows XML configuration for `Air-daemon`.

`DaemonStatus`, `ExitCode`, `Platform` and `PlatformInfo` complete the
directory.

> [!WARNING]
>
> The duplicate check is not an OS-level lock: two processes starting at the
> same moment can both pass it. Process liveness is decided by `ps`/`tasklist`
> output containing [`Air`][Air] 🪁 or `daemon`, so a reused PID running another
> program reads as not running. Service installation writes the file and, on
> systemd, runs `systemctl daemon-reload`; it does not enable, start or register
> the service. The launchd and Windows paths only write the file.

### Development Logging 🪵

`Configuration/Source/DevLog.rs` is a tag-filtered logger controlled by the
`Trace` environment variable, using the same tag vocabulary across
[`Mountain`][Mountain] ⛰️, [`Air`][Air] 🪁, [`Wind`][Wind] 🍃 and
[`Sky`][Sky] 🌌. With no `Trace` set, the daemon is silent.

**`Configuration/Source/DevLog.rs`**

```sh
Trace=lifecycle,grpc ./Air          # only lifecycle + gRPC
Trace=indexing,http ./Air           # indexing + HTTP
Trace=short ./Air                   # everything, compressed + deduped
```

Tags select subsystems; `short` keeps every tag but aliases long paths and
counts repeated lines. `dev_log!` checks
`Console::DevLog::Filter::IsEnabled::Fn(Tag)` before calling
`Console::DevLog::Write::Fn::Fn`; `SetConsoleEnabled` applies the live
`Logging.ConsoleEnabled` gate. `NowNano()` returns wall-clock nanoseconds since
the UNIX epoch. `EmitOTLPSpan` posts a span through
`Console::Telemetry::Emit::Traces::Span_Gated::Fn` with scope `air` and returns
immediately when `debug_assertions` is off. Telemetry is OTLP-only and opt-in in
development builds; no analytics endpoint is called.

> [!IMPORTANT]
>
> `DevLog` is development instrumentation and is independent of the structured
> `Logging` subsystem that writes the daemon's real log output. Span emission is
> compiled out of release builds and nothing guarantees a collector is
> listening.

### Supporting Subsystems ⚙️

These are the modules the sections above lean on, each a directory at the root
of `Configuration/Source/`.

| Module                                | What it provides                                                               |
| ------------------------------------- | ------------------------------------------------------------------------------ |
| `Configuration/Source/Resilience/`    | Circuit breakers, retries, timeouts and bulkhead execution                     |
| `Configuration/Source/Security/`      | Checksum verification, secure storage, rate limiting, audit events             |
| `Configuration/Source/Tracing/`       | Span generation, sampling and propagation contexts                             |
| `Configuration/Source/Metrics/`       | Counters for requests, downloads, indexing and resource use                    |
| `Configuration/Source/HealthCheck/`   | Per-service checks, degradation levels and recovery actions                    |
| `Configuration/Source/Configuration/` | Schema, load, validate and hot-reload of `AirConfig`                           |
| `Configuration/Source/HTTP/`          | `DNSPort`, `SecuredClient`, `SecuredClientBuilder`, `SecuredClientWithTimeout` |
| `Configuration/Source/CLI/`           | Parser, handler, output formatting and the daemon client                       |
| `Configuration/Source/Library.rs`     | Crate root re-exporting the modules above for integration tests                |
| `Configuration/Source/Template.rs`    | Local `C` lexeme                                                               |
| `Configuration/Source/Assembly.rs`    | Element assembly declaration                                                   |
| `Configuration/Source/Boundary.rs`    | Product-plane boundary gate                                                    |

`Configuration/Source/HTTP.rs` builds a reqwest client whose resolver is
`Mist::Resolver::Loopback` on `DNSPort()` only when the `MistDNS` feature is
compiled and `Mist::Function::Enabled::Fn()` holds; otherwise it returns a plain
reqwest builder. `DNSPort()` returns `Mist::Function::Port::Fn()` with the
feature and `0` without it.

`Configuration/Source/Resilience/` wraps outbound calls in retry with
exponential backoff and jitter, circuit breaking, bulkhead isolation, cascading
deadlines and an orchestrator. `ExecuteResilient` validates configurations,
refuses an open circuit unless `AttemptRecovery` succeeds, runs the future
through the bulkhead, records breaker outcomes, publishes `RetryEvent`s and
retries while attempts remain, the error is retryable and the budget allows.
`RedactSensitiveData` redacts password, token, API key, secret, Authorization,
credit-card and SSN patterns before error text enters a retry event or log.

`Configuration/Source/Security/` covers the inbound side: `ChecksumVerifier`
computes and verifies SHA-256 digests and compares equal-length values in
constant time (legacy MD5 was retired there and exists only as an optional
upstream update-feed additional checksum); `RateLimiter` and `TokenBucket`
enforce per-IP and per-client token buckets with a 300-second cleanup interval;
`SecureBytes` zeroizes its buffer on drop and compares in constant time;
`SecureStorage` provides a credential store with PBKDF2-HMAC-SHA256 derived
subkeys and master-key rotation; and `SecurityAuditor` records each event as a
typed `SecurityEvent` with `SecuritySeverity` (`Informational`, `Warning`,
`Error`, `Critical`) and `SecurityEventType` (`AuthSuccess`, `AuthFailure`,
`RateLimitViolation`, `KeyRotation`, `ConfigChange`, `AccessDenied`,
`KeyGenerated`, `DecryptionFailure`, `IntegrityCheckFailed`, `PolicyViolation`).

Audit history is in memory only, bounded by the auditor's retention cap, and
writes through `dev_log!`.

> [!WARNING]
>
> `SecureStorage`'s cipher is XOR of the plaintext with repeating subkey, nonce
> and salt bytes; it is not AES-GCM and provides no authentication or integrity
> check. The `AuthenticationService` password path is separate and uses
> AES-256-GCM. `ChecksumVerifier` reads whole files into memory and compares
> lengths before the constant-time comparison, so length is not hidden.

---

## Data Flow 📊

The following sequence shows how [`Mountain`][Mountain] ⛰️ delegates an update
task to [`Air`][Air] 🪁 and how [`Air`][Air] 🪁 answers the update, download and
apply RPCs.

```mermaid
sequenceDiagram
    participant Mountain as Mountain
    participant AirgRPC as Air Vine Server
    participant Updates as Update Manager
    participant Downloader as Download Manager
    participant Cloud as Update Server

    Mountain->>AirgRPC: CheckForUpdates(current_version, channel)
    AirgRPC->>Updates: CheckForUpdates()
    Updates->>Cloud: GET {UpdateServerURL}/check?version=...&platform=...&arch=...&channel=...
    Cloud-->>Updates: UpdateInfo or 204
    Updates-->>AirgRPC: Option<UpdateInfo>
    AirgRPC-->>Mountain: UpdateCheckResponse {update_available, version, download_url, release_notes}

    Mountain->>AirgRPC: DownloadUpdate(url, destination_path, checksum)
    AirgRPC->>Downloader: DownloadFile(url, destination_path, checksum)
    Downloader->>Cloud: HTTP GET with Range resume and retry
    Cloud-->>Downloader: bytes
    Downloader->>Downloader: SHA-256 verify when configured
    Downloader-->>AirgRPC: DownloadResult {path, size, checksum}
    AirgRPC-->>Mountain: DownloadResponse {success, file_path, file_size, checksum}

    Mountain->>AirgRPC: DownloadStream(url, headers)
    loop chunks of 8 MiB
        AirgRPC-->>Mountain: DownloadStreamResponse {chunk, total_size, downloaded, completed}
    end

    Mountain->>AirgRPC: ApplyUpdate(version, update_path)
    AirgRPC->>Updates: VerifyUpdate(update_path, None)
    Updates-->>AirgRPC: Ok(true)
    AirgRPC-->>Mountain: ApplyUpdateResponse {success: true}
    AirgRPC->>AirgRPC: after 2 s, stop background tasks and shut down
```

**Port allocation:**

- [`Air`][Air] 🪁 listens on `[::1]:50053` (reserved for the [`Air`][Air] 🪁
  daemon).
- [`Cocoon`][Cocoon] 🦋 uses `[::1]:50052` (the VS Code extension host).
- [`Mountain`][Mountain] ⛰️ uses `50051` (its own [`Vine`][Vine] 🌿 server).

**`Configuration/Source/Downloader/DownloadManager/Methods/Get/PauseDownload.rs`**

```rust
pub async fn PauseDownload(&self, DownloadID:&str) -> Result<()>
```

Pause, resume and cancel are addressed by download id, which is what lets a
transfer survive a dropped connection instead of restarting. The manager also
exposes `ResumeDownload`, `CancelDownload`, `GetDownloadStatus`,
`GetAllDownloads`, `GetActiveDownloadCount` and `GetStatistics`.

The update check returns `Ok(None)` when `Updates.Enabled` is false, when the
server replies 204, when the manifest version is not newer than the running
build, or when the manifest requires a newer minimum compatible version. The
check records `last_check`, `last_error` and `update_channel` on `UpdateStatus`,
then auto-downloads when `Updates.AutoDownload` is enabled.

The update manager's `DownloadUpdate` enforces disk space for twice the package
size, resumes a partial temp file with a `Range` header, verifies the primary
checksum, every additional checksum and the optional signature, and renames the
temp file into place. The download manager's `DownloadFile` validates the URL
and destination, registers the download, checks disk space when the per-download
`DownloadConfig.ValidateDiskSpace` flag is true (default true), downloads with
retry and circuit breaking, verifies the checksum when configured, and marks the
download `Completed` or `Failed`.

> [!NOTE]
>
> The `ApplyUpdate` RPC and `UpdateManager::ApplyUpdate(UpdateInfo)` are
> distinct. The RPC verifies the staged file, prepares a rollback marker and
> initiates graceful shutdown; the manager method re-verifies checksum(s) and
> signature, creates a backup, dispatches on `PackageFormat` and rolls back to
> the backup when the platform install returns `Err`.

---

## Integration Points 🔗

| Connecting Element          | Direction         | Mechanism                                       | Description                                                                                                                                                 |
| --------------------------- | ----------------- | ----------------------------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------- |
| [**Mountain**][Mountain] ⛰️ | Bidirectional     | [`Vine`][Vine] 🌿 `gRPC` over `Proto/Air.proto` | [`Mountain`][Mountain] spawns [`Air`][Air] 🪁 and connects as `air-main`; [`Air`][Air] serves the 17 `AirService` RPCs and streams download chunks back     |
| [**Vine**][Vine] 🌿         | Inbound/outbound  | Protocol layer                                  | `Proto/Air.proto` defines the service; [`Vine`][Vine] supplies route policy, session token, interceptor and optional TLS                                    |
| [**Mist**][Mist] 🌫️         | Outbound HTTP     | Optional DNS resolver                           | `Configuration/Source/HTTP/SecuredClientBuilder.rs` attaches `Mist::Resolver::Loopback` only with the `MistDNS` feature and `Mist::Function::Enabled::Fn()` |
| [**Common**][Common] 🧑🏻‍🏭     | Library           | Shared telemetry and boundary                   | `Common::Telemetry::Initialize::Fn(TelemetryTier::Air)` at boot; `Common::Boundary` owns the boundary rules                                                 |
| **Console**                 | Library           | Dev log and OTLP                                | `dev_log!` uses `Console::DevLog`; `EmitOTLPSpan` uses `Console::Telemetry`                                                                                 |
| [**Cocoon**][Cocoon] 🦋     | Neighbouring port | None                                            | [`Cocoon`][Cocoon] occupies `[::1]:50052`; [`Air`][Air] 🪁 logs that port at startup for reference                                                          |
| [**Cache**][Cache] 📦       | None              | None                                            | [`Cache`][Cache] runs inside [`Mountain`][Mountain] ⛰️; [`Air`][Air] 🪁 does not depend on [`Cache`][Cache]                                                 |
| [**Maintain**][Maintain] 💪🏻 | Build-time        | None                                            | Build and maintenance tooling; not linked into the daemon binary                                                                                            |

The [`Mist`][Mist] 🌫️ integration is conditional on the `MistDNS` feature and
the runtime gate. `Configuration/Source/HTTP/SecuredClientBuilder.rs` returns a
builder whose resolver is `Mist::Resolver::Loopback` on `DNSPort()` when the
`MistDNS` feature is compiled and `Mist::Function::Enabled::Fn()` holds.
`Configuration/Source/Updates/Manager/UpdateManager/Methods/New/FetchUpdateInfo.rs`
builds its client through `SecuredClientWithTimeout(DNSPort(), 30 s)`, so
`*.editor.land` resolution stays on the local resolver when the feature and
runtime gate are active.

[`Air`][Air] 🪁 is spawned automatically by [`Mountain`][Mountain] ⛰️ at
startup, from [`Mountain`][Mountain] ⛰️'s `AirStart` service, gated on the
`AirIntegration` build feature and the `Spawn` environment variable (`0` or
`false` disables it). [`Mountain`][Mountain] ⛰️ resolves the [`Air`][Air] 🪁
binary from the Tauri resource directory, `CARGO_TARGET_DIR`, the sibling
Element target directory or the working-tree layout, spawns it detached with
`VINE_AUTH_TOKEN`, `AIR_GRPC_ADDRESS`, `AIR_GRPC_BIND_ADDRESS` and
`AIR_LOG_DIR`, drains its stdout/stderr into [`Mountain`][Mountain] ⛰️'s dev
log, reaps the child, and connects through [`Vine`][Vine] 🌿 as `air-main`.

[`Mountain`][Mountain] ⛰️ does not probe for an existing daemon; a second
[`Air`][Air] 🪁 refuses to start when the PID file names a live [`Air`][Air] 🪁
process.

> [!WARNING]
>
> [`Mountain`][Mountain] ⛰️ degrades gracefully when [`Air`][Air] 🪁 is
> unavailable: `AirStart` returns `Ok(())` on every failure path, and the
> workbench continues without update, index or system-monitor capability.

---

## Configuration ⚙️

| Parameter                | Source                                                             | Description                                                                     |
| ------------------------ | ------------------------------------------------------------------ | ------------------------------------------------------------------------------- |
| Bind address             | `--Bind`, then `gRPC.BindAddress`, then `DefaultBindAddress`       | Default `[::1]:50053`; `--Bind` wins                                            |
| Configuration file       | `--Config` or the platform config directory's [`Air`][Air] 🪁.toml | `ConfigurationManager::ConfigPath`                                              |
| Environment prefix       | `ConfigurationManager`                                             | `AIR_`; eleven dotted paths are overridable                                     |
| Update server URL        | `Updates.UpdateServerURL`                                          | Default `https://update.editor.land`; checked when `Updates.Enabled` is true    |
| Update check interval    | `Updates.CheckIntervalHours`                                       | Default `6`; the background task polls the live section at most once per minute |
| Download cache directory | `Downloader.CacheDirectory`                                        | Default ~/.Air/cache; update staging and backups live beneath it                |
| Index directory          | `Indexing.IndexDirectory`                                          | Default ~/.Air/index; holds the persisted index                                 |
| Log file                 | `AIR_LOG_FILE`, then `AIR_LOG_DIR`, then `Logging.FilePath`        | Default ~/.Air/logs/Air.log; `RUST_LOG` wins over `Logging.Level`               |
| Log rotation             | `Logging.MaxFileSizeMb`, `Logging.MaxFiles`                        | Daily rotation with compression off; defaults 10 MB and 5 files                 |
| Update public key        | `LAND_UPDATE_PUBLIC_KEY`                                           | Base64 Ed25519 key; a signed package fails closed when unset                    |
| Telemetry                | `Common::Telemetry`                                                | OTLP only, opt-in in development; `DevLog` spans are debug-only                 |
| [`Mist`][Mist] 🌫️ DNS    | `MistDNS` feature plus runtime `Mist::Function::Enabled`           | Optional loopback resolver; off by default                                      |

The configuration file is modelled by `AirConfig` in
`Configuration/Source/Configuration/AirConfiguration.rs`, which groups settings
under `gRPC`, `Authentication`, `Updates`, `Downloader`, `Indexing`, `Logging`
and `Performance`, plus `SchemaVersion` and `Profile`.

| Section          | Defaults                                                                                                                                                                                        |
| ---------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `gRPC`           | `BindAddress` `[::1]:50053`, `MaxConnections` `100`, `RequestTimeoutSecs` `30`                                                                                                                  |
| `Authentication` | `Enabled` `true`, `CredentialsPath` ~/.Air/credentials, `TokenExpirationHours` `24`, `MaxSessions` `10`                                                                                         |
| `Updates`        | `Enabled` `true`, `CheckIntervalHours` `6`, `UpdateServerURL` `https://update.editor.land`, `AutoDownload` `true`, `AutoInstall` `false`, `Channel` `stable`                                    |
| `Downloader`     | `Enabled` `true`, `MaxConcurrentDownloads` `5`, `DownloadTimeoutSecs` `300`, `MaxRetries` `3`, `CacheDirectory` ~/.Air/cache                                                                    |
| `Indexing`       | `Enabled` `true`, `MaxFileSizeMb` `10`, `FileTypes` `*.rs`, `*.ts`, `*.js`, `*.json`, `*.toml`, `*.md`, `UpdateIntervalMinutes` `30`, `IndexDirectory` ~/.Air/index, `MaxParallelIndexing` `10` |
| `Logging`        | `Level` `info`, `FilePath` ~/.Air/logs/Air.log, `ConsoleEnabled` `true`, `MaxFileSizeMb` `10`, `MaxFiles` `5`                                                                                   |
| `Performance`    | `MemoryLimitMb` `512`, `CPULimitPercent` `50`, `DiskLimitMb` `1024`, `BackgroundTaskIntervalSecs` `60`                                                                                          |

`ConfigurationManager::LoadConfiguration` applies code defaults, then the TOML
file when present, then environment overrides, then schema and value validation.
`SaveConfiguration` validates, backs up an existing file when backup is on,
writes a `.tmp` sibling and renames it over the config path.
`RollbackConfiguration` copies the most recently modified file in
`.ConfigBackups` over the config path. The schema is generated and validated as
a Draft-07 subset covering `type`, `enum`, `pattern`, `minimum`, `maximum`,
`required`, `properties`, `items` and `format: hostname-port`.

`Configuration/Source/Configuration/ConfigurationManager/Methods/Get/GetEnvironmentMappings.rs`
returns eleven mappings:

| Variable                                                                             | Read by                                                                                           |
| ------------------------------------------------------------------------------------ | ------------------------------------------------------------------------------------------------- |
| `AIR_GRPC_BIND_ADDRESS`, `AIR_GRPC_MAX_CONNECTIONS`, `AIR_GRPC_REQUEST_TIMEOUT_SECS` | `Configuration/Source/Configuration/ConfigurationManager/Methods/Is/ApplyEnvironmentOverrides.rs` |
| `AIR_AUTH_ENABLED`, `AIR_AUTH_CREDENTIALS_PATH`, `AIR_AUTH_TOKEN_EXPIRATION_HOURS`   | `Configuration/Source/Configuration/ConfigurationManager/Methods/Is/ApplyEnvironmentOverrides.rs` |
| `AIR_UPDATE_ENABLED`, `AIR_UPDATE_AUTO_DOWNLOAD`, `AIR_UPDATE_AUTO_INSTALL`          | `Configuration/Source/Configuration/ConfigurationManager/Methods/Is/ApplyEnvironmentOverrides.rs` |
| `AIR_LOGGING_LEVEL`, `AIR_LOGGING_CONSOLE_ENABLED`                                   | `Configuration/Source/Configuration/ConfigurationManager/Methods/Is/ApplyEnvironmentOverrides.rs` |
| `AIR_LOG_JSON`, `AIR_LOG_FILE`, `AIR_LOG_DIR`                                        | `Configuration/Source/Binary/Support/Logging/ResolveLoggingSettings.rs`                           |
| `AIR_DAEMON_ADDRESS`                                                                 | `Configuration/Source/Binary/Support/Address/ResolveDaemonAddress.rs`                             |
| `RUST_LOG`                                                                           | Logging environment filter; wins over `Logging.Level`                                             |
| `Trace`                                                                              | `Configuration/Source/DevLog.rs`                                                                  |
| `LAND_UPDATE_PUBLIC_KEY`                                                             | `Configuration/Source/Updates/Manager/UpdateManager/Methods/Verify/VerifySignature.rs`            |
| `VINE_AUTH_TOKEN`                                                                    | [`Vine`][Vine] 🌿 session token; set by [`Mountain`][Mountain] ⛰️ when spawning [`Air`][Air] 🪁   |

Hot reload is implemented in `Configuration/Source/Configuration/HotReload.rs`
and its `Config` and `gRPC` children. `ConfigHotReload::New` stores the initial
configuration, hashes it and starts the reload request processor. `Reload`
re-reads the file, applies the same `AIR_*` environment overrides and schema
validation as startup, runs validators in descending priority, returns early
when the hash is unchanged, and otherwise swaps the active configuration,
records the diff and broadcasts a `ConfigChangeEvent`. It retries up to
`max_retries` with exponential backoff and rolls back when auto-rollback is on.

`EnableFileWatching` watches the configuration directory; each `Manual`,
`Signal`, `FileChange` and `Periodic` request is debounced (the delay is fixed
at 500 ms) before `Reload`. History is capped at 1000 records. `SetValue`
refuses a path whose environment variable is set, writes the file and calls
`Reload`.

`RunDaemon` subscribes to change events and applies successful reloads through
`ApplicationState::ReplaceConfiguration`. The downloader re-reads the live
`Downloader` section for its cache directory, HTTP timeout and per-download
retry/timeout settings; the updater re-reads `Updates.Channel` and the check
interval; the authentication service re-reads `Authentication.CredentialsPath`
before credentials operations. `Logging.ConsoleEnabled` is live.
`Logging.FilePath`, `Logging.Level` and rotation changes, and a
`gRPC.BindAddress` change, require a daemon restart; a bind-address change
requests that restart automatically. `Restart` shuts down gracefully and
relaunches the same executable with the same arguments; named services restart
in place through their background task or index recovery.

> [!NOTE]
>
> [`Air`][Air] 🪁's own logging reads `AIR_LOG_JSON`, `AIR_LOG_FILE` and
> `AIR_LOG_DIR`. `RUST_LOG` is an environment filter and wins over
> `Logging.Level`; an explicit `RUST_LOG` value in the shell changes the running
> daemon's verbosity. The `Logging.ConsoleEnabled` gate controls `dev_log!`
> output immediately at startup and after each successful hot reload.

---

## Related Documentation 📚

- [Architecture.md][AirArch] - responsibility, boundaries, components,
  interfaces, data flow, startup sequence and configuration
- [README.md][AirReadme] - documentation index, shape, source map and boundaries
- [Cache][CacheArch] - process-wide mmap and canonical-path caches
- [Common][CommonArch] - shared contracts, boundary and telemetry
- [Echo][EchoArch] - work-stealing task scheduler
- [Mountain][MountainArch] - main backend application; spawns and connects to
  Air
- [Vine][VineArch] - gRPC protocol layer, route policy, session token and TLS
- [Mist][MistArch] - optional local DNS resolver
- [Land Architecture][LandArch] - system architecture
- [InterComponentProtocol][LandProto] - gRPC protocol specification
- [BuildPipeline][LandBuild] - build pipeline

---

**Project Maintainers:** Source Open
([Source/Open@Editor.Land](mailto:Source/Open@Editor.Land)) | [GitHub
Repository][Air] |
[Report an Issue](https://github.com/CodeEditorLand/Air/issues)

---

## Reference Links 🔗

[Air]:
	https://github.com/CodeEditorLand/Air/blob/Current/Documentation/GitHub/README.md
[AirArch]:
	https://github.com/CodeEditorLand/Air/blob/Current/Documentation/GitHub/Architecture.md
[AirDeep]:
	https://github.com/CodeEditorLand/Air/blob/Current/Documentation/GitHub/DeepDive.md
[AirReadme]:
	https://github.com/CodeEditorLand/Air/blob/Current/Documentation/GitHub/README.md
[Cache]:
	https://github.com/CodeEditorLand/Cache/blob/Current/Documentation/GitHub/README.md
[CacheArch]:
	https://github.com/CodeEditorLand/Cache/blob/Current/Documentation/GitHub/Architecture.md
[Cocoon]:
	https://github.com/CodeEditorLand/Cocoon/blob/Current/Documentation/GitHub/README.md
[Common]:
	https://github.com/CodeEditorLand/Common/blob/Current/Documentation/GitHub/README.md
[CommonArch]:
	https://github.com/CodeEditorLand/Common/blob/Current/Documentation/GitHub/Architecture.md
[Echo]:
	https://github.com/CodeEditorLand/Echo/blob/Current/Documentation/GitHub/README.md
[EchoArch]:
	https://github.com/CodeEditorLand/Echo/blob/Current/Documentation/GitHub/Architecture.md
[Editor]: https://github.com/DependencyCodeEditorLand/Editor
[Exchange]:
	https://github.com/CodeEditorLand/Exchange/blob/Current/Documentation/GitHub/README.md
[Grove]:
	https://github.com/CodeEditorLand/Grove/blob/Current/Documentation/GitHub/README.md
[Land]: https://github.com/CodeEditorLand/Land
[LandArch]:
	https://github.com/CodeEditorLand/Land/blob/Current/Documentation/GitHub/Architecture.md
[LandBuild]:
	https://github.com/CodeEditorLand/Land/blob/Current/Documentation/GitHub/BuildPipeline.md
[LandProto]:
	https://github.com/CodeEditorLand/Land/blob/Current/Documentation/GitHub/InterComponentProtocol.md
[Maintain]:
	https://github.com/CodeEditorLand/Maintain/blob/Current/Documentation/GitHub/README.md
[Mist]:
	https://github.com/CodeEditorLand/Mist/blob/Current/Documentation/GitHub/README.md
[MistArch]:
	https://github.com/CodeEditorLand/Mist/blob/Current/Documentation/GitHub/Architecture.md
[Mountain]:
	https://github.com/CodeEditorLand/Mountain/blob/Current/Documentation/GitHub/README.md
[MountainArch]:
	https://github.com/CodeEditorLand/Mountain/blob/Current/Documentation/GitHub/Architecture.md
[Rest]:
	https://github.com/CodeEditorLand/Rest/blob/Current/Documentation/GitHub/README.md
[SideCar]:
	https://github.com/CodeEditorLand/SideCar/blob/Current/Documentation/GitHub/README.md
[Sky]:
	https://github.com/CodeEditorLand/Sky/blob/Current/Documentation/GitHub/README.md
[Vine]:
	https://github.com/CodeEditorLand/Vine/blob/Current/Documentation/GitHub/README.md
[VineArch]:
	https://github.com/CodeEditorLand/Vine/blob/Current/Documentation/GitHub/Architecture.md
[Water]: https://github.com/CodeEditorLand/Water
[Wind]:
	https://github.com/CodeEditorLand/Wind/blob/Current/Documentation/GitHub/README.md
[Worker]:
	https://github.com/CodeEditorLand/Worker/blob/Current/Documentation/GitHub/README.md
