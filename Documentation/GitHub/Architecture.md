# [`Air`][Air] 🪁: Background Daemon

[`Air`][Air] 🪁 is the persistent `Rust` daemon that runs alongside
[`Mountain`][Mountain] ⛰️ and owns the background work of the
[**Land**][Land] 🏞️ Code Editor: update checks and installation, resumable
downloads, authentication and credential handling, workspace indexing, health
monitoring, configuration hot reload and a [`Vine`][Vine] 🌿 `gRPC` service. The
crate is declared in `Cargo.toml` with a library target named `LibraryAir`
rooted at [`Configuration/Source/Library.rs`][AirLibrary] and a single binary
target named [`Air`][Air] 🪁 rooted at
[`Configuration/Source/Binary.rs`][AirBinary]. The wire contract lives at
[`Proto/Air.proto`][AirProto], and [`Configuration/Build.rs`][AirBuild] compiles
it into Cargo's OUT_DIR as air.rs.

---

## Table of Contents 📑

1. [Overview](#overview)
2. [Architecture](#architecture)
3. [Module Map](#module-map)
4. [Services](#services)
5. [Data Flow](#data-flow)
6. [Startup Sequence](#startup-sequence)
7. [Configuration](#configuration)
8. [Shim Compatibility](#shim-compatibility)
9. [Related Documentation](#related-documentation)

---

## Overview 📋

| Attribute    | Value                                                                                                                |
| ------------ | -------------------------------------------------------------------------------------------------------------------- |
| Language     | `Rust` (edition 2024)                                                                                                |
| Crate type   | Library (`LibraryAir`) plus binary ([`Air`][Air] 🪁)                                                                 |
| IPC          | `gRPC` (`tonic` via [`Vine`][Vine] 🌿) on `[::1]:50053` by default                                                   |
| Dependencies | `tokio`, `tonic`, `prost`, `reqwest`, `ring`, [`Common`][Common] 🧑🏻‍🏭, [`Vine`][Vine] 🌿, [`Mist`][Mist] 🌫️ (optional) |
| Managed by   | [`Mountain`][Mountain] ⛰️ `AirStart` when `AirIntegration` is compiled and `Spawn` is enabled                        |

Two facts decide how the rest of this document is organised. [`Air`][Air] 🪁 is
a library plus a thin binary, and every subsystem is a directory of
single-purpose files rather than one large module.

| Property         | Value                                                                                                                                                                    |
| ---------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| Library target   | `LibraryAir`, rooted at `Configuration/Source/Library.rs`                                                                                                                |
| Binary target    | [`Air`][Air] 🪁, rooted at `Configuration/Source/Binary.rs`                                                                                                              |
| Default features | none; optional `appimage`, `deb`, `rpm`, `MistDNS` and `ReactorIndexing`                                                                                                 |
| Client role      | [`Air`][Air] 🪁 ships its own `gRPC` client (`Configuration/Source/Client/`) for CLI commands, scripts and tests; it does not call [`Mountain`][Mountain] ⛰️ over `gRPC` |
| Server role      | [`Air`][Air] 🪁 hosts `AirService` (17 RPCs) on the configured bind address, default `[::1]:50053`                                                                       |
| Wire contract    | `Proto/Air.proto`, compiled by `Configuration/Build.rs`                                                                                                                  |

---

## Architecture 🏗️

[`Air`][Air] 🪁 is structured around a central [`Vine`][Vine] 🌿 `gRPC` server
that receives task delegation from [`Mountain`][Mountain] ⛰️. Internal modules
handle distinct responsibilities: updates, downloads, authentication, indexing,
health, configuration, plugins, resilience, security and observability.

```mermaid
graph TB
    subgraph Air["Air Daemon"]
        gRPC["Vine gRPC Server<br/>AirService, default [::1]:50053"]
        UM["Update Manager<br/>check / download / verify / apply / rollback"]
        DL["Downloader<br/>queue / chunks / retries / rate limit"]
        AUTH["Authentication<br/>sessions / credentials / signing"]
        IX["Indexing<br/>scan / symbols / search / store"]
        HC["Health Check<br/>probes / history / recovery"]
        STATE["Application State<br/>services / requests / resources"]
        CFG["Configuration<br/>TOML / schema / hot reload"]
        OBS["Logging / Metrics / Tracing / DevLog"]
        HTTP["HTTP clients<br/>optional Mist resolver"]

        gRPC --> UM
        gRPC --> DL
        gRPC --> AUTH
        gRPC --> IX
        gRPC --> HC
        gRPC --> STATE
        gRPC --> CFG
        UM --> HTTP
        DL --> HTTP
        UM --> OBS
        DL --> OBS
        AUTH --> OBS
        IX --> OBS
        HC --> OBS
    end

    MOUNTAIN["Mountain<br/>AirStart spawn + Vine client"] -->|"gRPC AirService"| gRPC
```

> [!NOTE]
>
> Every network request enters through the [`Vine`][Vine] 🌿 server; background
> work runs from timers and the service background tasks, and the `HTTP` clients
> are the outbound path.

```text
                    +------------------------------------------+
                    |               Mountain                    |
                    |  AirStart spawns Air and connects as      |
                    |  air-main over Vine gRPC                  |
                    +-------------------+----------------------+
                                        |
                                        | gRPC (default [::1]:50053)
                                        v
+----------------------------------------------------------------+
|                        Air Daemon                               |
|                                                                 |
|  +------------------+  +------------------+  +----------------+ |
|  | Vine Server      |  | Update Manager   |  | Downloader     | |
|  | (AirService,     |  | (check, download,|  | (queue, chunks,| |
|  |  17 RPCs)        |  |  verify, apply,  |  |  retries, rate | |
|  |                  |  |  rollback)       |  |  limit)        | |
|  +------------------+  +------------------+  +----------------+ |
|                                                                 |
|  +------------------+  +------------------+  +----------------+ |
|  | Authentication   |  | Indexing         |  | Health Check   | |
|  | (sessions,       |  | (file index,     |  | (probes,       | |
|  |  credentials,    |  |  symbols, search)|  |  history,      | |
|  |  signing)        |  |                  |  |  recovery)     | |
|  +------------------+  +------------------+  +----------------+ |
|                                                                 |
|  +------------------+  +------------------+  +----------------+ |
|  | ApplicationState |  | Configuration    |  | Plugins        | |
|  | (shared state)   |  | (TOML, schema,   |  | (contract,     | |
|  |                  |  |  hot reload)     |  |  model, runtime)| |
|  +------------------+  +------------------+  +----------------+ |
+----------------------------------------------------------------+
```

> [!NOTE]
>
> The boxes are runtime services; the module map below names the directory that
> implements each one. `Configuration/Source/Binary/Support/Daemon/RunDaemon.rs`
> owns the boot order that wires them together.

### Runtime Composition 🧩

The daemon is assembled in one direction. The binary owns the process, the
library owns the subsystems, and the server owns the request path.

| Layer     | Path                                     | Responsibility                                                                                                                         |
| --------- | ---------------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------- |
| Process   | `Configuration/Source/Binary.rs`         | Owns `main`, the `Tokio` runtime and the shutdown signal                                                                               |
| Boot      | `Configuration/Source/Binary/Support/`   | Argument parsing, environment checks, configuration and logging setup, service initialization, state file and address resolution       |
| Library   | `Configuration/Source/Library.rs`        | Declares every subsystem module plus `Version`, `DefaultBindAddress`, `DefaultConfigFile`, `ProtocolVersion`, `AirError` and `Utility` |
| Transport | `Configuration/Source/Vine/`             | Hosts `AirService` and maps protobuf requests into subsystem calls                                                                     |
| State     | `Configuration/Source/ApplicationState/` | The shared handle every service reads and writes                                                                                       |
| Client    | `Configuration/Source/Client/`           | [`Air`][Air] 🪁's own `gRPC` client surface (`AirClient` and `AirServiceProvider`) for CLI commands, scripts and tests                 |
| Build     | `Configuration/Build.rs`                 | Compiles `Proto/Air.proto` and bakes the package version                                                                               |
| Assembly  | `Configuration/Source/Assembly.rs`       | `Compositional::Element_Assembly!` declaration                                                                                         |
| Boundary  | `Configuration/Source/Boundary.rs`       | Product-plane boundary gate delegated to `Common::Boundary`                                                                            |

> [!IMPORTANT]
>
> Nothing in `Configuration/Source/Library.rs` reaches back into
> `Configuration/Source/Binary.rs`, which is what lets integration tests link
> `LibraryAir` without starting a daemon.

### Element Assembly 🧩

`Configuration/Source/Assembly.rs` declares the materials [`Air`][Air] 🪁
implements, the provider keys it requires and the key it provides.

| Material         | Division  | Operation | Input        | Output     |
| ---------------- | --------- | --------- | ------------ | ---------- |
| `Daemon`         | Motion    | `Invoke`  | `command`    | `status`   |
| `HealthCheck`    | Evidence  | `Verify`  | `probe`      | `verdict`  |
| `Metrics`        | Evidence  | `Measure` | `sample`     | `series`   |
| `Tracing`        | Evidence  | `Explain` | `span`       | `trace`    |
| `Updates`        | Survey    | `Acquire` | `channel`    | `artifact` |
| `Authentication` | Evidence  | `Verify`  | `credential` | `identity` |
| `Indexing`       | Archive   | `Index`   | `tree`       | `index`    |
| `Plugins`        | Formation | `Bind`    | `parts`      | `plugin`   |

The assembly requires `clock` and `socket` and provides `daemon`.

### Boundary Gate 🛡️

`Configuration/Source/Boundary.rs` delegates every rule to `Common::Boundary`.
`Report` scans the [`Air`][Air] 🪁 tree with the silent-null scan enabled, and
`Check` refuses as `air_boundary refused: <detail>`. The gate scans text rather
than a `Rust` AST; [`Air`][Air] 🪁 has no generated tree, so the gate does not
read Water ledgers. [`Water`][Water] 💧 is one of the 17 Elements; it is a
retired VS Code parity research archive excluded from the root Cargo workspace.

`Test/Boundary.rs` runs `Common::Boundary_Tests!(Air)` and adds two focused
tests: `Test/Boundary/UpdateSignatureFailsClosed.rs` and
`Test/Boundary/PanicPathsStayContained.rs`.

---

## Module Map 🗺️

Every row below is a directory or file that exists under the Element root. Paths
are relative to the Element root; the code tree lives under
`Configuration/Source/`.

| Path                                       | Purpose                                                                                                                                                                                                                                                                                                                                                      |
| ------------------------------------------ | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| `Configuration/Source/Library.rs`          | Crate root: module tree, constants, `AirError`, `Result`, `Utility`                                                                                                                                                                                                                                                                                          |
| `Configuration/Source/Binary.rs`           | Binary entry point: runs `RunDaemon` and shuts the logger down                                                                                                                                                                                                                                                                                               |
| `Configuration/Source/Binary/`             | Boot support: `Configuration/Source/Binary/Support/Address`, `Configuration/Source/Binary/Support/CLI`, `Configuration/Source/Binary/Support/Daemon`, `Configuration/Source/Binary/Support/Log`, `Configuration/Source/Binary/Support/Logging`, `Configuration/Source/Binary/Support/MetricsExport`, `Configuration/Source/Binary/Support/State`, `Trace.rs` |
| `Configuration/Source/Assembly.rs`         | Element assembly declaration                                                                                                                                                                                                                                                                                                                                 |
| `Configuration/Source/Boundary.rs`         | Product-plane boundary gate                                                                                                                                                                                                                                                                                                                                  |
| `Configuration/Source/Template.rs`         | Local `C` lexeme                                                                                                                                                                                                                                                                                                                                             |
| `Configuration/Source/ApplicationState.rs` | Module root for the shared daemon state                                                                                                                                                                                                                                                                                                                      |
| `Configuration/Source/Authentication.rs`   | Module root for sessions, credentials and keys                                                                                                                                                                                                                                                                                                               |
| `Configuration/Source/CLI.rs`              | Module root for the verb surface, dispatch and output formatting                                                                                                                                                                                                                                                                                             |
| `Configuration/Source/Client.rs`           | Module root for the `gRPC` client and provider                                                                                                                                                                                                                                                                                                               |
| `Configuration/Source/Configuration.rs`    | Module root for TOML configuration, schema validation and hot reload                                                                                                                                                                                                                                                                                         |
| `Configuration/Source/Daemon.rs`           | Module root for PID-file lifecycle and platform service files                                                                                                                                                                                                                                                                                                |
| `Configuration/Source/DevLog.rs`           | Tag-filtered development logging, `otel_span!`, `NowNano` and the console gate                                                                                                                                                                                                                                                                               |
| `Configuration/Source/Downloader.rs`       | Module root for the download queue, chunks, retries and rate limit                                                                                                                                                                                                                                                                                           |
| `Configuration/Source/HealthCheck.rs`      | Module root for probes, history, degradation levels and recovery                                                                                                                                                                                                                                                                                             |
| `Configuration/Source/HTTP.rs`             | Module root for secured HTTP clients and optional [`Mist`][Mist] 🌫️ DNS                                                                                                                                                                                                                                                                                      |
| `Configuration/Source/Indexing.rs`         | Module root for file indexing, symbols, scanning, storage and search                                                                                                                                                                                                                                                                                         |
| `Configuration/Source/Logging.rs`          | Module root for the context logger, rotation and sensitive-data filtering                                                                                                                                                                                                                                                                                    |
| `Configuration/Source/Metrics.rs`          | Module root for process-wide counters and Prometheus text export                                                                                                                                                                                                                                                                                             |
| `Configuration/Source/Plugins.rs`          | Module root for plugin contract, model and runtime                                                                                                                                                                                                                                                                                                           |
| `Configuration/Source/Resilience.rs`       | Module root for retry, circuit breaker, bulkhead and timeout                                                                                                                                                                                                                                                                                                 |
| `Configuration/Source/Security.rs`         | Module root for rate limiting, checksum verification, secure storage and audit                                                                                                                                                                                                                                                                               |
| `Configuration/Source/Tracing.rs`          | Module root for the in-memory span store, sampling and propagation                                                                                                                                                                                                                                                                                           |
| `Configuration/Source/Updates.rs`          | Module root for update lifecycle, checksums, platform packages and rollback                                                                                                                                                                                                                                                                                  |
| `Configuration/Source/Vine.rs`             | Module root for the generated bindings, server and error aliases                                                                                                                                                                                                                                                                                             |
| `Configuration/Build.rs`                   | Build script: compiles `Proto/Air.proto` and bakes the version                                                                                                                                                                                                                                                                                               |
| `Proto/Air.proto`                          | `AirService` contract with 17 RPCs                                                                                                                                                                                                                                                                                                                           |
| `Test/Assembly.rs`                         | `Compositional::Element_Assembly_Test!(Air, "Air")`                                                                                                                                                                                                                                                                                                          |
| `Test/Boundary.rs`                         | Product-plane boundary tests                                                                                                                                                                                                                                                                                                                                 |
| `Source/Template.rs`                       | Element index card source                                                                                                                                                                                                                                                                                                                                    |

### Subsystem Directories 📁

Each subsystem is a directory of single-purpose files. These are the
second-level units a reader meets when opening the tree.

| Unit                                                                                                                                                                                                | Parent                                 | What it holds                                                                                                                                                                |
| --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | -------------------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `Configuration/Source/Binary/Support/`                                                                                                                                                              | `Binary`                               | `Address` (bind and daemon address resolution), `CLI` (command handling), `Daemon` (`RunDaemon`, validation, shutdown), `Log`, `Logging`, `MetricsExport`, `State`           |
| `Configuration/Source/Client/AirClient/`                                                                                                                                                            | `Client`                               | Low-level `gRPC` client: `Core`, `DTO`, `RPC`, `DefaultAirServerAddress`, `IntoRequestExt`                                                                                   |
| `Configuration/Source/Client/AirServiceProvider/`                                                                                                                                                   | `Client`                               | High-level facade with per-domain methods and request ids                                                                                                                    |
| `Configuration/Source/Configuration/AirConfiguration/`                                                                                                                                              | `Configuration`                        | Typed configuration structs and defaults in `Default`, `Default2`..`Default6`, `Methods`                                                                                     |
| `Configuration/Source/Configuration/ConfigurationManager/`                                                                                                                                          | `Configuration`                        | Load, save, validate, environment overrides, backups, JSON import/export and profile defaults                                                                                |
| `Configuration/Source/Configuration/HotReload/`                                                                                                                                                     | `Configuration`                        | `Config` (manager, validators, change events) and `gRPC` (per-section validators)                                                                                            |
| `Configuration/Source/Configuration/Schema/`                                                                                                                                                        | `Configuration`                        | Draft-07 schema generation and validation                                                                                                                                    |
| `Configuration/Source/Vine/Server/`                                                                                                                                                                 | `Vine`                                 | `AirVinegRPCService`, `ConnectionMetadata`, `MatchURLScheme` and checksum helpers                                                                                            |
| `Configuration/Source/Vine/Error/`                                                                                                                                                                  | `Vine`                                 | `AirCompat` constructors and the `Result` alias                                                                                                                              |
| `Configuration/Source/Updates/Manager/UpdateManager/Methods/`                                                                                                                                       | `Configuration/Source/Updates/Manager` | `New`, `Verify`, `Verify2`, `Resume`, `Live` and `Calculate` method groups                                                                                                   |
| `Configuration/Source/Updates/Lifecycle/`                                                                                                                                                           | `Updates`                              | `DownloadSession`, `InstallationStatus`, `RollbackHistory`, `RollbackState`                                                                                                  |
| `Configuration/Source/Updates/Contract/`                                                                                                                                                            | `Updates`                              | `UpdateInfo`, `UpdateChannel`, `UpdateStatus`, `UpdateTelemetry`, `PackageFormat`, platform metadata and version comparison                                                  |
| `Configuration/Source/Updates/Checksum/`                                                                                                                                                            | `Updates`                              | `ChecksumUtil` for SHA-256, SHA-512, CRC32 and legacy upstream-feed MD5 compatibility helpers and verification outcomes                                                      |
| `Configuration/Source/Downloader/DownloadManager/Methods/`                                                                                                                                          | `Downloader`                           | `New`, `Get`, `Set`, `Queue`, `Validate` and `Calculate` method groups                                                                                                       |
| `Configuration/Source/Downloader/Type/`                                                                                                                                                             | `Downloader`                           | `DownloadConfig`, `DownloadStatus`, `DownloadResult`, `DownloadState`, `DownloadPriority`, `QueuedDownload`, `DownloadStatistics`, `ProgressCallback`                        |
| `Configuration/Source/Downloader/RateLimit/`                                                                                                                                                        | `Downloader`                           | Token bucket construction, refill and consumption                                                                                                                            |
| `Configuration/Source/Indexing/Scan/`                                                                                                                                                               | `Indexing`                             | `ScanDirectory`, `ScanFile` and their helpers                                                                                                                                |
| `Configuration/Source/Indexing/Process/`                                                                                                                                                            | `Indexing`                             | `ProcessContent`, `ExtractSymbols` and symbol helpers                                                                                                                        |
| `Configuration/Source/Indexing/Language/`                                                                                                                                                           | `Indexing`                             | `ParseRust` and `ParseTypeScript`                                                                                                                                            |
| `Configuration/Source/Indexing/State/`                                                                                                                                                              | `Indexing`                             | `CreateState`, `UpdateState` and the `FileIndex`, `FileMetadata`, `SymbolInfo`, `SymbolLocation` contracts                                                                   |
| `Configuration/Source/Indexing/Store/`                                                                                                                                                              | `Indexing`                             | `StoreEntry`, `UpdateIndex` and `QueryIndex`                                                                                                                                 |
| `Configuration/Source/Indexing/Watch/`                                                                                                                                                              | `Indexing`                             | `Handle` (debounced event handler, change types) and `Processed` (path filters)                                                                                              |
| `Configuration/Source/Indexing/Background/`                                                                                                                                                         | `Indexing`                             | `Background` (`StartAll`, `BackgroundTask`, `GetWatcherStatus`) and `Max` (`StartFileWatcher`, `StartDebounceProcessor`, `StartBackgroundTasks`, `BackgroundIndexerContext`) |
| `Configuration/Source/HealthCheck/Manager/HealthCheckManager/`                                                                                                                                      | `HealthCheck`                          | `New`, `Check`, `Handle` and `Restartg` method groups                                                                                                                        |
| `Configuration/Source/HealthCheck/Contract/`                                                                                                                                                        | `HealthCheck`                          | `HealthStatus`, `HealthCheckLevel`, `DegradationLevel`, `RecoveryActionType`, `RecoveryTrigger`, `ResourceWarningType`, `WarningSeverity`                                    |
| `Configuration/Source/HealthCheck/Record/`                                                                                                                                                          | `HealthCheck`                          | `HealthCheckConfig`, `HealthCheckRecord`, `HealthCheckResponse`, `HealthStatistics`, `ServiceHealth`, `RecoveryAction`, `ResourceWarning`, `PerformanceIndicators`           |
| `Configuration/Source/Plugins/Contract/`                                                                                                                                                            | `Plugins`                              | `Plugin`, `PluginHooks`, `PluginManifest`, `PluginMetadata`, `PluginPermission`, `PluginCapability`, `PluginDependency`                                                      |
| `Configuration/Source/Plugins/Model/`                                                                                                                                                               | `Plugins`                              | `PluginRegistry`, `PluginState`, `PluginInfo`, `PluginMessage`, `PluginDiscoveryResult`, `PluginValidationResult`                                                            |
| `Configuration/Source/Plugins/Runtime/`                                                                                                                                                             | `Plugins`                              | `PluginManager`, `PluginLoader`, `PluginSandboxConfig`, `PluginSandboxManager`, `APIVersion`, `EventBus`                                                                     |
| `Configuration/Source/Logging/ContextLogger/`                                                                                                                                                       | `Logging`                              | Context-aware logger and its rotating file writer                                                                                                                            |
| `Configuration/Source/Logging/LogManager/`                                                                                                                                                          | `Logging`                              | Rotation, cleanup and file management                                                                                                                                        |
| `Configuration/Source/Logging/LogRotationConfig/`                                                                                                                                                   | `Logging`                              | Rotation policy validation and tracing rotation mapping                                                                                                                      |
| `Configuration/Source/Logging/SensitiveDataConfig/`, `Configuration/Source/Logging/SensitiveDataFilter/`                                                                                            | `Logging`                              | Redaction settings, compiled patterns and replacement                                                                                                                        |
| `Configuration/Source/Logging/LogContext/`, `Configuration/Source/Logging/StructuredLogEntry/`                                                                                                      | `Logging`                              | Context fields and structured entries                                                                                                                                        |
| `Configuration/Source/Metrics/MetricsCollector/`                                                                                                                                                    | `Metrics`                              | Counter, update, record and export methods                                                                                                                                   |
| `Configuration/Source/Metrics/GetMetrics/`                                                                                                                                                          | `Metrics`                              | Process-wide collector instance and initialization                                                                                                                           |
| `Configuration/Source/Metrics/MetricsData/`                                                                                                                                                         | `Metrics`                              | Derived success, error and download rates                                                                                                                                    |
| `Configuration/Source/Metrics/AggregationValidator/`, `Configuration/Source/Metrics/MetricGuard/`, `Configuration/Source/Metrics/MinMaxUpdate.rs`                                                   | `Metrics`                              | Aggregation checks, scoped increments and min/max updates                                                                                                                    |
| `Configuration/Source/Resilience/Retry/`                                                                                                                                                            | `Resilience`                           | Retry policy, manager, budget and events                                                                                                                                     |
| `Configuration/Source/Resilience/CircuitBreaker/`                                                                                                                                                   | `Resilience`                           | State transitions, statistics and configuration                                                                                                                              |
| `Configuration/Source/Resilience/BulkheadExecutor/`                                                                                                                                                 | `Resilience`                           | Concurrency isolation                                                                                                                                                        |
| `Configuration/Source/Resilience/Timeout/`                                                                                                                                                          | `Resilience`                           | Deadlines and remaining time                                                                                                                                                 |
| `Configuration/Source/Resilience/ResilienceOrchestrator/`                                                                                                                                           | `Resilience`                           | Combined retry, circuit breaker and bulkhead execution                                                                                                                       |
| `Configuration/Source/Security/Audit.rs`, `Configuration/Source/Security/RateLimit.rs`, `Configuration/Source/Security/Storage.rs`                                                                  | `Security`                             | Category routers whose children own the types                                                                                                                                |
| `Configuration/Source/Authentication/AuthenticationService/`                                                                                                                                        | `Authentication`                       | `New`, `Update`, `Save` and `Cleanup` method groups                                                                                                                          |
| `Configuration/Source/ApplicationState/ApplicationState/`                                                                                                                                           | `ApplicationState`                     | `New`, `Register`, `Get` and `Update` method groups                                                                                                                          |
| `Configuration/Source/Daemon/DaemonManager/`                                                                                                                                                        | `Daemon`                               | `New`, `Cleanup`, `Generate` and `Install` method groups                                                                                                                     |
| `Configuration/Source/CLI/CommandTypes/`, `Configuration/Source/CLI/OutputFormatter/`, `Configuration/Source/CLI/ResponseTypes/`, `Configuration/Source/CLI/Run/`, `Configuration/Source/CLI/Verb/` | `CLI`                                  | Command model, formatters, response types, dispatch and verb definitions                                                                                                     |
| `Configuration/Source/DevLog/`                                                                                                                                                                      | `DevLog.rs`                            | Console gate, `EmitOTLPSpan`, `NowNano`, `OTelSpan` and `DevLog`                                                                                                             |
| `Configuration/Source/HTTP/`                                                                                                                                                                        | `HTTP.rs`                              | `DNSPort`, `SecuredClient`, `SecuredClientBuilder`, `SecuredClientWithTimeout`                                                                                               |
| `Configuration/Source/Boundary/`                                                                                                                                                                    | `Boundary.rs`                          | `Scan`, `Report`, `Check`, `Summary`, `FORBIDDENTOKENS` and `FORBIDDENDEPS`                                                                                                  |

> [!NOTE]
>
> `Configuration/Source/Vine/Generated.rs` includes the generated air.rs from
> Cargo's OUT_DIR; there is no checked-in generated directory. The
> [`Vine`][Vine] 🌿 crate owns the canonical host, IPC provider,
> application-state access and protocol constants, and [`Air`][Air] 🪁 imports
> them at the call site.

### gRPC Service Definition (Proto/Air.proto) 📜

```protobuf
service AirService {
  // Authentication operations
  rpc Authenticate(AuthenticationRequest) returns (AuthenticationResponse);

  // Update operations
  rpc CheckForUpdates(UpdateCheckRequest) returns (UpdateCheckResponse);
  rpc DownloadUpdate(DownloadRequest) returns (DownloadResponse);
  rpc ApplyUpdate(ApplyUpdateRequest) returns (ApplyUpdateResponse);

  // Download operations
  rpc DownloadFile(DownloadRequest) returns (DownloadResponse);
  rpc DownloadStream(DownloadStreamRequest) returns (stream DownloadStreamResponse);

  // File indexing operations
  rpc IndexFiles(IndexRequest) returns (IndexResponse);
  rpc SearchFiles(SearchRequest) returns (SearchResponse);
  rpc GetFileInfo(FileInfoRequest) returns (FileInfoResponse);

  // Status and monitoring
  rpc GetStatus(StatusRequest) returns (StatusResponse);
  rpc HealthCheck(HealthCheckRequest) returns (HealthCheckResponse);
  rpc GetMetrics(MetricsRequest) returns (MetricsResponse);

  // Resource management
  rpc GetResourceUsage(ResourceUsageRequest) returns (ResourceUsageResponse);
  rpc SetResourceLimits(ResourceLimitsRequest) returns (ResourceLimitsResponse);

  // Configuration management
  rpc GetConfiguration(ConfigurationRequest) returns (ConfigurationResponse);
  rpc UpdateConfiguration(UpdateConfigurationRequest) returns (UpdateConfigurationResponse);

  // Daemon lifecycle
  rpc Restart(RestartRequest) returns (RestartResponse);
}
```

The schema declares one service, `AirService`, with seventeen RPCs grouped by
domain:

| Domain         | RPCs                                                |
| -------------- | --------------------------------------------------- |
| Authentication | `Authenticate`                                      |
| Updates        | `CheckForUpdates`, `DownloadUpdate`, `ApplyUpdate`  |
| Downloads      | `DownloadFile`, `DownloadStream` (server-streaming) |
| Indexing       | `IndexFiles`, `SearchFiles`, `GetFileInfo`          |
| Monitoring     | `GetStatus`, `HealthCheck`, `GetMetrics`            |
| Resources      | `GetResourceUsage`, `SetResourceLimits`             |
| Configuration  | `GetConfiguration`, `UpdateConfiguration`           |
| Lifecycle      | `Restart`                                           |

> [!IMPORTANT]
>
> `Configuration/Build.rs` compiles `Proto/Air.proto` with `tonic_prost_build`,
> emitting both client and server bindings and well-known types into Cargo's
> OUT_DIR. `Configuration/Source/Vine/Generated.rs` includes the generated
> air.rs as `Vine::Generated::air`.

---

## Services 🔌

### Update Manager 🔄

The update manager owns the update lifecycle.
`Configuration/Source/Updates/Manager/UpdateManager.rs` is the manager; its
methods live under
`Configuration/Source/Updates/Manager/UpdateManager/Methods/`.

| Phase    | Operation                                     | Description                                                                                                                                                                                                                                                                                                                                                                  |
| -------- | --------------------------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Check    | `CheckForUpdates`                             | Fetches the configured update server's check endpoint with version, platform, architecture and channel, retries with backoff and a circuit breaker, ignores same or older versions and versions below `min_compatible_version`, updates `UpdateStatus`, records telemetry and auto-downloads when `Updates.AutoDownload` is enabled                                          |
| Download | `DownloadUpdate`                              | Validates disk space for twice the package size, reuses a matching `DownloadSession`, resumes a partial temp file with a `Range` header, streams chunks, verifies the primary checksum, every additional checksum and the optional signature, then renames the temp file into place                                                                                          |
| Verify   | `VerifyUpdate`, `VerifyChecksumWithAlgorithm` | A missing or zero-length file returns `Ok(false)`; otherwise checks the manifest checksum(s), size, optional Ed25519 signature and the platform code signature through `Common::Domain::PlatformSignature` (Windows Authenticode, macOS Gatekeeper/pkgutil, Linux detached `.asc`/`.sig`; fail closed). A signed package fails closed when `LAND_UPDATE_PUBLIC_KEY` is unset |
| Apply    | `ApplyUpdate`                                 | Re-verifies checksum(s), signature and the platform code signature, creates a backup of the executable, config and data directories, dispatches on `PackageFormat`, and rolls back to the backup when the install step returns `Err`                                                                                                                                         |
| Rollback | `RollbackToBackup`, `RollbackToVersion`       | Verifies the backup checksum and restores the executable, config and data directories; `RollbackHistory` keeps `max_versions = 5`                                                                                                                                                                                                                                            |

Representative files:

- `Configuration/Source/Updates/Manager/UpdateManager/Methods/New/CheckForUpdates.rs` -
  check flow and auto-download.
- `Configuration/Source/Updates/Manager/UpdateManager/Methods/New/DownloadUpdate.rs` -
  resumable download and verification.
- `Configuration/Source/Updates/Manager/UpdateManager/Methods/New/ApplyUpdate.rs` -
  verification, backup, platform dispatch and rollback.
- `Configuration/Source/Updates/Manager/UpdateManager/Methods/Verify/VerifySignature.rs` -
  Ed25519 verification against `LAND_UPDATE_PUBLIC_KEY`.
- `Configuration/Source/Updates/Manager/UpdateManager/Methods/Verify/CreateBackup.rs` -
  recursive backup and checksum.
- `Configuration/Source/Updates/Manager/UpdateManager/Methods/Verify/RollbackToBackup.rs` -
  backup restore.
- `Configuration/Source/Updates/Manager/UpdateManager/Methods/Verify2/ApplyWindowsUpdate.rs`,
  `ApplyMacOSUpdate.rs`, `ApplyLinuxAppImageUpdate.rs`,
  `ApplyLinuxDebUpdate.rs`, `ApplyLinuxRpmUpdate.rs` - platform package
  installers.
- `Configuration/Source/Updates/Manager/UpdateManager/Methods/Verify2/RecordTelemetry.rs` -
  update telemetry.
- `Configuration/Source/Updates/Contract/UpdateInfo.rs`,
  `Configuration/Source/Updates/Contract/UpdateChannel.rs` - manifest and
  channel types.
- `Configuration/Source/Updates/Lifecycle/RollbackHistory.rs`,
  `Configuration/Source/Updates/Lifecycle/RollbackState.rs`,
  `Configuration/Source/Updates/Lifecycle/DownloadSession.rs` - lifecycle state.
- `Configuration/Source/Updates/Checksum/ChecksumUtil.rs` - checksum helpers.
- `Configuration/Source/Updates/Manager/UpdateManager/Methods/Live/BackgroundTask.rs` -
  periodic check; it re-reads the live `Updates` section at most once per
  minute, so `Enabled` and `CheckIntervalHours` changes take effect without a
  restart.

The update RPC path and the manager methods are distinct. The `CheckForUpdates`
RPC calls `UpdateManager::CheckForUpdates`, which may auto-download through
`UpdateManager::DownloadUpdate`. The `DownloadUpdate` RPC calls
`DownloadManager::DownloadFile` with the request's URL, destination and
checksum. The `ApplyUpdate` RPC validates the staged file, prepares a rollback
marker, verifies the file through `UpdateManager::VerifyUpdate(path, None)`,
returns success and triggers graceful shutdown; the platform install
implementation is `UpdateManager::ApplyUpdate(UpdateInfo)`. The rollback marker
records intent: [`Vine`][Vine] 🌿's `PerformRollback` checks and removes the
marker and restores no binaries or configuration.

> [!NOTE]
>
> Update telemetry is serialized and logged only in debug builds; no analytics
> endpoint is called. `CheckForUpdates` emits no push event; callers read the
> RPC reply or `GetStatus`/`update_available`.

### Download Manager 📥

The resilient download manager handles update packages, extension downloads,
language server binaries and dependency fetching.
`Configuration/Source/Downloader/DownloadManager.rs` is the manager; its methods
live under `Configuration/Source/Downloader/DownloadManager/Methods/`.

| Feature     | Implementation                                                                                                                                                                                   |
| ----------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| Resume      | `Range` headers for partial downloads; `DownloadSession` and temp-file handling; `ResumeDownload` by download id                                                                                 |
| Retry       | `DownloadWithRetry` exponential backoff with `Downloader.MaxRetries` (default 3) and a circuit breaker; the [`Vine`][Vine] 🌿 handler's `DownloadFileWithRetry` backs off `2^retry` seconds      |
| Progress    | Stored on `DownloadStatus`; `DownloadStream` streams `DownloadStreamResponse` chunks (8 MiB) with `downloaded`, `total_size`, `completed` and `error`; the manager invokes no progress callbacks |
| Bandwidth   | `RateLimit` token bucket, default 100 MB/s; `SetBandwidthLimit` clamps to `[1, 1000]` MB/s                                                                                                       |
| Concurrent  | Priority queue (`QueueDownload`), concurrency limiter default 5 permits; `SetMaxConcurrentDownloads` clamps to `[1, 20]`                                                                         |
| Chunks      | `DownloadFileWithChunks` fetches ranges in parallel for files of at least 50 MiB and reassembles them; smaller files use `DownloadFile`                                                          |
| Checksum    | `VerifyChecksum` and `CalculateChecksum` perform SHA-256 comparison (case-insensitive, optional `sha256:` prefix)                                                                                |
| Disk space  | `ValidateDiskSpace` when enabled (Windows `GetDiskFreeSpaceExW`, Unix `statvfs`)                                                                                                                 |
| Live config | Re-reads the live `Downloader` section for cache directory, HTTP timeout, `Enabled` gate and per-download retry/timeout settings; a disabled section refuses new downloads                       |

Representative files:

- `Configuration/Source/Downloader/DownloadManager/Methods/New/DownloadFileWithConfig.rs` -
  URL and destination validation, disk-space check, retry, checksum verification
  and final status. -
  `Configuration/Source/Downloader/DownloadManager/Methods/Validate/DownloadWithRetry.rs` -
  retry and circuit breaking. -
  `Configuration/Source/Downloader/DownloadManager/Methods/Validate/PerformDownload.rs` -
  transfer loop. -
  `Configuration/Source/Downloader/DownloadManager/Methods/Queue/QueueDownload.rs`,
  `ProcessQueue.rs`, `BackgroundTaskLoop.rs` - queue and background loop. -
  `Configuration/Source/Downloader/DownloadManager/Methods/Set/DownloadFileWithChunks.rs`,
  `ReassembleChunks.rs` - chunked transfers. -
  `Configuration/Source/Downloader/DownloadManager/Methods/Set/SetBandwidthLimit.rs`,
  `SetMaxConcurrentDownloads.rs` - runtime limits. -
  `Configuration/Source/Downloader/RateLimit.rs` - token bucket. -
  `Configuration/Source/Downloader/Type/DownloadConfig.rs`, `DownloadStatus.rs`,
  `DownloadResult.rs` - request, status and result types.

> [!WARNING]
>
> `ProcessQueue` spawns `DownloadFileWithConfig`, which generates its own
> download id, so the queued id is not the one used for status updates. Each
> `DownloadWithRetry` builds a fresh circuit breaker, so it cannot trip across
> downloads. Localhost and private-range hosts are rejected only in release
> builds. `SetMaxConcurrentDownloads` changes the limiter for the running
> process; a live configuration change does not rebuild the permit count.

### Indexing Service 🔍

`FileIndexer` is the facade at
`Configuration/Source/Indexing/FileIndexer/FileIndexer.rs`. It owns the shared
`FileIndex`, the index directory, a watcher slot, an indexing semaphore and a
corruption flag. `FileIndexer::New` expands and creates the index directory,
loads or creates the index, verifies its integrity and marks the `indexing`
service running. `IndexDirectory` scans with `ScanDirectoriesParallel`, indexes
files in parallel under `MaxParallelIndexing`, records metadata and symbols,
removes deleted files, updates metadata, saves the index and returns counters.

The index lives at
`Configuration/Source/Indexing/State/CreateState/Contract/FileIndex.rs` and is
persisted as a file_index.json inside the configured index directory.
`SearchFiles` delegates to `QueryIndexSearch` under a read lock; `SearchMode`
supports `Literal`, `Regex`, `Fuzzy` and `Exact` queries. `SearchSymbols`,
`GetFileInfo`, `GetFileSymbols`, `GetIndexStatistics` and
`RecoverFromCorruption` complete the facade.

| Stage         | Directory                                   | Representative function                                                                                                                                                                                                                                                                                                              |
| ------------- | ------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| Discover      | `Configuration/Source/Indexing/Scan/`       | `ScanDirectory` (`Configuration/Source/Indexing/Scan/ScanDirectory/Scan/ScanDirectory.rs`), `ScanDirectoriesParallel` (`Configuration/Source/Indexing/Scan/ScanDirectory/Matches/ScanDirectoriesParallel.rs`), `GetDefaultExcludePatterns` (`Configuration/Source/Indexing/Scan/ScanDirectory/Matches/GetDefaultExcludePatterns.rs`) |
| Extract       | `Configuration/Source/Indexing/Process/`    | `DetectLanguage` and `TokenizeContent` (`Configuration/Source/Indexing/Process/ProcessContent/Detect/`), `ExtractSymbols` (`Configuration/Source/Indexing/Process/ExtractSymbols/Extract/ExtractSymbols.rs`)                                                                                                                         |
| Parse         | `Configuration/Source/Indexing/Language/`   | `ExtractRustSymbols` (`Configuration/Source/Indexing/Language/ParseRust/ExtractRustSymbols.rs`), `ExtractTypeScriptSymbols` (`Configuration/Source/Indexing/Language/ParseTypeScript/ExtractTypeScriptSymbols.rs`)                                                                                                                   |
| Mutate        | `Configuration/Source/Indexing/State/`      | `AddFileToIndex` (`Configuration/Source/Indexing/State/UpdateState/Add/AddFileToIndex.rs`), `UpdateContentIndex` (`Configuration/Source/Indexing/State/UpdateState/Update/UpdateContentIndex.rs`)                                                                                                                                    |
| Persist/query | `Configuration/Source/Indexing/Store/`      | `SaveIndex` (`Configuration/Source/Indexing/Store/StoreEntry/Save/SaveIndex.rs`), `LoadIndexWithRecovery` (`Configuration/Source/Indexing/Store/StoreEntry/Load/LoadIndexWithRecovery.rs`), `QueryIndexSearch` (`Configuration/Source/Indexing/Store/QueryIndex/Max/QueryIndexSearch.rs`)                                            |
| Watch         | `Configuration/Source/Indexing/Watch/`      | `DebouncedEventHandler` (`Configuration/Source/Indexing/Watch/Handle/DebouncedEventHandler.rs`), `ShouldWatchPath` (`Configuration/Source/Indexing/Watch/Processed/ShouldWatchPath.rs`)                                                                                                                                              |
| Background    | `Configuration/Source/Indexing/Background/` | `StartFileWatcher`, `StartDebounceProcessor` and `StartBackgroundTasks` (`Configuration/Source/Indexing/Background/Max/`), `StartAll` (`Configuration/Source/Indexing/Background/Background/StartAll.rs`)                                                                                                                            |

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

### Authentication Service 🔐

`Configuration/Source/Authentication/AuthenticationService.rs` is the service
and its methods live under
`Configuration/Source/Authentication/AuthenticationService/`.

- `AuthenticationService::New` expands the configured credentials path, loads or
  creates the credentials store, generates an Ed25519 signing key pair and a
  32-byte AES-256-GCM encryption key in memory, creates the session map and
  marks the `authentication` service running.

- `AuthenticateUser` refuses empty input, validates the stored credential by
  decrypting its `EncryptedPassword` with AES-256-GCM and comparing the
  plaintext, generates a URL-safe base64 token signed with the Ed25519 key,
  inserts an expiring session into `Sessions`, updates `LastUsed` and returns
  the token. - `StartBackgroundTasks` spawns a 300-second loop that removes
  expired or invalid sessions and saves the credentials
  store.CredentialsPath`and reloads the credentials store when the path changed;`AuthenticateUser`
  and the periodic save call it before reading credentials.

The stored record shape is `AuthSession::Credentials::AuthSessionCredentials` in
`Configuration/Source/Authentication/AuthSession.rs`: `UserID`, `Provider`,
`EncryptedPassword`, `LastUsed` and `IsValid`. Credentials are keyed by
`{Provider}:{Username}`; sessions are keyed by `SessionID`.

> [!NOTE]
>
> The signing and encryption keys are generated in memory and are not persisted.
> The credentials file is JSON and stores the encrypted password field alongside
> the record metadata. `Authentication.MaxSessions` is stored and exposed by
> `GetConfiguration`; the service does not enforce a session cap. The
> `Authentication.CredentialsPath` default is ~/.Air/credentials and
> `Authentication.TokenExpirationHours` defaults to 24.

### Application State 🗃️

`Configuration/Source/ApplicationState/ApplicationState.rs` is the shared handle
threaded through every service. The [`Vine`][Vine] 🌿 server holds it, each RPC
reads or mutates it, and health reporting reads it back out.

| Field               | Holds                                                                                      |
| ------------------- | ------------------------------------------------------------------------------------------ |
| `Configuration`     | Live `AirConfiguration`, guarded by an `RwLock`                                            |
| `ConfigurationPath` | Explicit `--Config` path, when one was supplied                                            |
| `BindAddress`       | Effective `gRPC` bind address the server bound                                             |
| `ServiceStatus`     | Status for `authentication`, `updates`, `downloader`, `indexing`, `grpc` and `connections` |
| `ActiveRequest`     | In-flight request bookkeeping                                                              |
| `Metrics`           | Request, latency and error counters                                                        |
| `Resources`         | Memory, CPU, disk and network snapshot                                                     |
| `Connection`        | Per-peer connection records                                                                |
| `BackgroundTask`    | Handles the daemon can abort at shutdown                                                   |
| `RestartNotify`     | Restart request from the gRPC service to `RunDaemon`                                       |

`ApplicationState::New` seeds zeroed metrics and resources, empty maps and the
six service names in `Starting` state. `RegisterConnection` refuses empty IDs,
protocol version 0, duplicate connection IDs and more than 10
[`Mountain`][Mountain] ⛰️ connections per client. `UpdateConfiguration`
validates the patched configuration through
`ConfigurationManager::ImportFromJSON`, persists it through
`ConfigurationManager::SaveConfiguration` and swaps the live configuration;
`ReplaceConfiguration` validates a hot-reloaded configuration and swaps it
without writing the file. `SetResourceLimits` stores the caps and
`CheckResourceLimits` compares them with the last sampled usage; no background
task enforces them. `UpdateResourceUsage` samples memory and CPU only and leaves
disk and network figures unchanged.

Representative files:

- `Configuration/Source/ApplicationState/ApplicationState/New/New/New.rs` -
  construction. -
  `Configuration/Source/ApplicationState/ApplicationState/New/New/RegisterConnection.rs` -
  connection admission and limits. -
  `Configuration/Source/ApplicationState/ApplicationState/Register/Register/RegisterBackgroundTask.rs` -
  background task tracking. -
  `Configuration/Source/ApplicationState/ApplicationState/Update/Update/UpdateConfiguration.rs`,
  `ReplaceConfiguration.rs` - configuration updates. -
  `Configuration/Source/ApplicationState/ApplicationState/Get/Set/RequestRestart.rs`,
  `WaitForRestartRequest.rs` - restart handoff. -
  `Configuration/Source/ApplicationState/ApplicationState/New/Get/CleanupStaleConnections.rs` -
  stale connection cleanup.

> [!NOTE]
>
> `ServiceStatus::Error` carries a `String`, so a failed service reports why it
> failed rather than only that it did. `GetNextMountainConnection` returns the
> first active [`Mountain`][Mountain] ⛰️ entry rather than a round-robin choice.

### Plugin System 🧩

`Configuration/Source/Plugins/` extends the daemon with a plugin contract, model
and runtime. A plugin is a directory with a plugin.json manifest discovered
under the loader's plugin paths. `PluginManager` in
`Configuration/Source/Plugins/Runtime/PluginManager.rs` validates metadata, the
[`Air`][Air] 🪁 version, the API version and dependencies, then drives a plugin
through load, start, stop and unload.

| Concern  | Files                                                                                                                                                                              |
| -------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Contract | `Configuration/Source/Plugins/Contract/Plugin.rs`, `PluginHooks.rs`, `PluginManifest.rs`, `PluginMetadata.rs`, `PluginPermission.rs`, `PluginCapability.rs`, `PluginDependency.rs` |
| Model    | `Configuration/Source/Plugins/Model/PluginRegistry.rs`, `PluginState.rs`, `PluginInfo.rs`, `PluginMessage.rs`, `PluginDiscoveryResult.rs`, `PluginValidationResult.rs`             |
| Runtime  | `Configuration/Source/Plugins/Runtime/PluginManager.rs`, `PluginLoader.rs`, `PluginSandboxConfig.rs`, `PluginSandboxManager.rs`, `APIVersion.rs`, `EventBus.rs`                    |

The `Plugin` trait extends `PluginHooks` and adds metadata, sandbox
configuration, permissions, message handling, state and capability checks. Its
defaults are closed: `permissions` returns an empty vector, `HasCapability` and
`HasPermission` return `false`, and `Message` returns an error naming the sender
unless a plugin overrides it.

Native executable entries (a Windows .exe or a Unix file with an execute bit)
run as child processes with `AIR_PLUGIN_ID` and `AIR_PLUGIN_MANIFEST` in the
environment and captured stdout/stderr tails. JavaScript/TypeScript entries,
`.wasm` modules, batch files and other non-executable entries are manifest-only,
and their lifecycle hooks refuse explicitly because [`Air`][Air] 🪁 has no
script or WASM plugin runtime.

> [!WARNING]
>
> Permissions are not enforced: `ValidateCapabilitiesAndPermissions` only logs
> warnings and returns `Ok(())`, and `CheckInterPluginPermission` always returns
> `true`. The sandbox flag selects a stored `PluginSandboxConfig` and a log
> line; no OS-level isolation is applied, so every sandbox field is advisory.
> Crash detection is pull-based through `GetState` or the next
> `OnLoad`/`OnStart`, not a background watcher.

### Client Layer 📡

`Configuration/Source/Client/` is [`Air`][Air] 🪁's client-side view of its own
server, used by CLI commands, scripts and integration tests. It is two layers,
not one.

- **`AirClient`** - the low-level wrapper. It connects a tonic `Endpoint`, keeps
  the shared channel behind `Arc<Mutex<AirServiceClient<Channel>>>`, and exposes
  `DefaultAirServerAddress::Const`, the constant `"[::1]:50053"`. Clones share
  one channel. A malformed address is `AirError::Validation`; a failed
  connection is `AirError::Network`. There is no reconnect or retry. -
  **`AirServiceProvider`** - the high-level facade. It wraps `Arc<AirClient>`,
  generates a request id per call through `Utility::GenerateRequestID`, and
  forwards to the client. `CheckForUpdates` returns `Ok(Some(info))` when an
  update is offered and `Ok(None)` when the daemon reports no update.

Per-message DTOs live one per file beneath
`Configuration/Source/Client/AirClient/DTO/`: `AirMetrics`, `AirStatus`,
`DownloadStream`, `DownloadStreamChunk`, `ExtendedFileInfo`, `FileInfo`,
`FileResult`, `Files`, `IndexInfo`, `ResourceUsage`, `Status` and `UpdateInfo`.
Per-RPC implementations live beneath
`Configuration/Source/Client/AirClient/RPC/` in `Auth`, `Configuration`,
`Downloads`, `Indexing`, `Status` and `Updates`; the provider's per-domain
methods live beneath `Configuration/Source/Client/AirServiceProvider/`.

> [!NOTE]
>
> Both layers are cheap to clone; the interior `tokio::sync::Mutex` serialises
> concurrent RPCs onto the one channel. [`Air`][Air] 🪁 does not ship a
> [`Mountain`][Mountain] ⛰️ client: it is the server that
> [`Mountain`][Mountain] ⛰️ calls, and its outbound network access is HTTP
> through `Configuration/Source/HTTP.rs`.

### Boot Pipeline 🔧

`Configuration/Source/Binary/Support/Daemon/RunDaemon.rs` turns configuration
into running services. The sequence is:

| Step       | Unit                                                                                                                                          | Entry point                                                                                                                                                                                                                          |
| ---------- | --------------------------------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| Telemetry  | `Common::Telemetry`                                                                                                                           | `Common::Telemetry::Initialize::Fn(TelemetryTier::Air)`                                                                                                                                                                              |
| Arguments  | `Configuration/Source/CLI/`                                                                                                                   | `Root::CLIRootRow::parse`, `Run::Fn`; CLI commands initialize environment-only logging, run and exit                                                                                                                                 |
| Validate   | `Configuration/Source/Binary/Support/Daemon/`                                                                                                 | `ValidateEnvironment`, `ValidateConfiguration`                                                                                                                                                                                       |
| Observe    | `Configuration/Source/Metrics/`, `Configuration/Source/Tracing/`                                                                              | `GetMetrics::Initialize::Fn`, `TraceGenerator::Initialize::Fn(None)`                                                                                                                                                                 |
| Configure  | `Configuration/Source/Configuration/`                                                                                                         | `ConfigurationManager::New::Fn`, `LoadConfiguration` under a 10-second timeout, schema and value validation                                                                                                                          |
| Logging    | `Configuration/Source/Binary/Support/Logging/`                                                                                                | `InitializeLoggingWithConfig`, `ResolveLoggingSettings`; `SetConsoleEnabled`                                                                                                                                                         |
| Lock       | `Configuration/Source/Daemon/`                                                                                                                | `DaemonManager::New`, `AcquireLock` under a 5-second timeout                                                                                                                                                                         |
| State      | `Configuration/Source/ApplicationState/`                                                                                                      | `ApplicationState::ApplicationStateApplicationState::New` under a 10-second timeout, `SetConfigurationPath`, `AttachApplicationState`                                                                                                |
| Hot reload | `Configuration/Source/Configuration/HotReload/`                                                                                               | `ConfigHotReload::New`, `EnableFileWatching`, `SubscribeChanges`, `ReplaceConfiguration`                                                                                                                                             |
| Services   | `Configuration/Source/Authentication/`, `Configuration/Source/Updates/`, `Configuration/Source/Downloader/`, `Configuration/Source/Indexing/` | `AuthenticationService::New`, `UpdateManager::new`, `DownloadManager::new`, `FileIndexer::New` under 10-second timeouts                                                                                                              |
| Health     | `Configuration/Source/HealthCheck/`                                                                                                           | Register `authentication`, `updates`, `downloader` and `indexing` as `Functional`, `grpc` as `Responsive`, `connections` as `Alive`                                                                                                  |
| Bind       | `Configuration/Source/Vine/`                                                                                                                  | Resolve `--Bind`, then `gRPC.BindAddress`, then `DefaultBindAddress`; assert route policy, create the session interceptor and optional TLS, then `SpawnBindTaskWithShutdown`                                                         |
| Monitors   | `RunDaemon`                                                                                                                                   | Connection monitor every 60 seconds, health monitor every 30 seconds, service background tasks and the daemon state file                                                                                                             |
| Shutdown   | `RunDaemon`                                                                                                                                   | Wait for SIGINT/SIGTERM or a restart request; stop the server with a 30-second timeout, abort background tasks with a 10-second timeout, stop services, release the lock, remove the state file and relaunch after a restart request |

`SelectPort` is not a separate startup module:
`Configuration/Source/Binary/Support/Address/ResolveBindAddress.rs` validates
the bind address before the server is built, and
`Vine::Route::Guard::Assert_Bind::Fn` refuses a non-loopback bind address on
loopback-only routes or requires TLS on remote routes. The daemon writes a state
file under the platform config directory's [`Air`][Air] 🪁 folder with the bind
address and config path so CLI commands can find a daemon started with custom
flags. A stale state file from a crashed daemon is detected by a short TCP
reachability probe, removed, and address resolution falls through to the
configured address.

> [!IMPORTANT]
>
> `RunDaemon` calls `Vine::Security::Token::SessionToken::Fn` and
> `Vine::Server::Security::SessionInterceptor::Struct::FromPolicy`. The session
> token is read from `VINE_AUTH_TOKEN` when set and non-empty. TLS is configured
> through `Vine::Security::TLS::ServerTLSFromEnv::Fn` when the environment
> supplies it.

### Observability 📈

Four independent subsystems answer "what is the daemon doing", each with its own
directory, plus the separate development logger.

| Subsystem   | Directory                           | What it produces                                                            |
| ----------- | ----------------------------------- | --------------------------------------------------------------------------- |
| Logging     | `Configuration/Source/Logging/`     | Structured entries, rotation, sensitive-data filtering and a context logger |
| Metrics     | `Configuration/Source/Metrics/`     | Process-wide counters and Prometheus-compatible text lines                  |
| Tracing     | `Configuration/Source/Tracing/`     | An in-memory span store, sampling decisions and W3C propagation contexts    |
| HealthCheck | `Configuration/Source/HealthCheck/` | Multi-level checks, history, degradation levels and recovery actions        |
| DevLog      | `Configuration/Source/DevLog.rs`    | Tag-filtered console lines and debug-only OTLP span emission                |

`Configuration/Source/Logging/ContextLogger.rs` installs the `tracing`
subscriber once per logger (JSON or text to stderr, plus an optional rotating
file appender). File path precedence is `AIR_LOG_FILE`, then `AIR_LOG_DIR`, then
the configured `Logging.FilePath`; `RUST_LOG` wins over `Logging.Level`.
Configured rotation is daily with compression off, using `Logging.MaxFileSizeMb`
and `Logging.MaxFiles`. `Configuration/Source/Logging/SensitiveDataFilter.rs`
applies six built-in regex patterns (password, token, secret, API/private key,
`Authorization: Bearer` and credential values) and any compiled custom patterns,
replacing matches with `[REDACTED]`. `Logging.ConsoleEnabled` is a live gate on
`dev_log!` output.

`Configuration/Source/Metrics/MetricsCollector.rs` holds atomic counters for
requests, latency, errors, resources and per-subsystem operations;
`ExportMetrics` renders Prometheus text lines. `GetMetrics` returns the
process-wide collector. The `GetMetrics` RPC serves the application state's
performance and request fields, and `GetStatus` returns version, uptime, request
counters, average response time, memory and CPU.
`Configuration/Source/Binary/Support/MetricsExport/HandleMetricsRequest.rs` is
not called from `RunDaemon`, and no /metrics HTTP endpoint is started.

`Configuration/Source/Tracing/TraceGenerator.rs` is an in-memory span store with
sampling, W3C traceparent parsing, attribute and error sanitisation and JSON
export. It is not persisted or exported off-process and has no automatic
cleanup. `TraceGenerator::Initialize` runs during boot.

`Configuration/Source/HealthCheck/Manager/HealthCheckManager.rs` registers
probes, records history and dispatches recovery. `HealthCheckConfig` defaults
are a 30-second check interval, 100 history records, 3 consecutive failures, a
5000 ms response-time threshold, auto recovery enabled and a 60-second recovery
timeout. `CheckService` runs the named probe under a 10-second timeout; the
overall health is `Unhealthy` if any service is, else `Degraded` if any is, else
`Healthy` if any is, else `Unknown`. The health monitor in `RunDaemon` checks
the five service names every 30 seconds.

> [!NOTE]
>
> The `HealthCheck` RPC replies `healthy: true` and a timestamp; the internal
> `HealthCheckManager` history and recovery rules are not consulted by that
> handler. The connection monitor cleans up connections older than 300 seconds.

### Developer Logging 🔦

`Configuration/Source/DevLog.rs` is separate from
`Configuration/Source/Logging/`. It is tag-filtered developer tracing gated by
the `Trace` environment variable, and the same tags work across
[`Mountain`][Mountain] ⛰️, [`Air`][Air] 🪁, [`Wind`][Wind] 🍃 and
[`Sky`][Sky] 🌌. With `Trace` unset the daemon is silent.

| Value         | Effect                                                     |
| ------------- | ---------------------------------------------------------- |
| `Trace=all`   | Every tag                                                  |
| `Trace=short` | Every tag, compressed and deduplicated                     |
| `Trace=grpc`  | One tag; combine with commas, as in `Trace=lifecycle,grpc` |
| unset         | Nothing - the daemon runs silent                           |

Available tags include `vfs`, `ipc`, `config`, `lifecycle`, `storage`,
`extensions`, `update`, `grpc`, `indexing`, `http`, `daemon`, `security`,
`metrics`, `air`, `resilience` and `bootstrap`.

`dev_log!` checks `Console::DevLog::Filter::IsEnabled::Fn(Tag)` before calling
`Console::DevLog::Write::Fn::Fn`; `SetConsoleEnabled` applies the live
`Logging.ConsoleEnabled` gate. `NowNano()` returns wall-clock nanoseconds since
the UNIX epoch. `EmitOTLPSpan` posts a span through
`Console::Telemetry::Emit::Traces::Span_Gated::Fn` with scope `air` and returns
immediately when `debug_assertions` is off. Telemetry is OTLP-only and opt-in in
development builds; no analytics endpoint is called.

> [!NOTE]
>
> In short mode consecutive duplicate messages collapse to a single line with an
> `(x14)`-style suffix and long app-data paths are aliased to `$APP`.

### Resilience and Security 🛡️

`Configuration/Source/Resilience/` wraps outbound calls in retry with
exponential backoff and jitter (`Retry.rs`), circuit breaking
(`CircuitBreaker.rs`), bulkhead isolation (`BulkheadExecutor.rs`), cascading
deadlines (`Timeout.rs`) and an orchestrator (`ResilienceOrchestrator.rs`).
`ExecuteResilient` validates the configurations, refuses an open circuit unless
`AttemptRecovery` succeeds, runs the future through the bulkhead, records
breaker outcomes, publishes `RetryEvent`s and retries while attempts remain, the
error is retryable and the budget allows. `RedactSensitiveData` redacts
password, token, API key, secret, Authorization, credit-card and SSN patterns in
error text before it enters a retry event or log.

`Configuration/Source/Security/` covers the inbound side: `ChecksumVerifier.rs`
computes and verifies SHA-256 digests and compares equal-length values in
constant time (legacy MD5 was retired there and exists only as an optional
upstream update-feed additional checksum); `RateLimiter.rs` and `TokenBucket.rs`
enforce per-IP and per-client token buckets with a 300-second cleanup interval;
`SecureBytes.rs` zeroizes its buffer on drop and compares in constant time;
`SecureStorage.rs` provides a credential store with PBKDF2-HMAC-SHA256 derived
subkeys and master-key rotation; and `SecurityAuditor.rs` records each event as
a typed `SecurityEvent` with `SecuritySeverity` (`Informational`, `Warning`,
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

### Daemon and CLI 🖥️

`Configuration/Source/Daemon/` owns process lifecycle: `DaemonManager.rs`
acquires and releases a PID-file lock, reports status and generates or installs
platform service files; `DaemonStatus.rs`, `ExitCode.rs`, `Platform.rs` and
`PlatformInfo.rs` complete the directory. `AcquireLock` writes
`<pid>|<timestamp>|CHECKSUM:<sha256>` to a temp sibling and renames it to the
PID file. The duplicate check is not an OS-level lock, and service installation
writes the unit or plist or Windows XML and runs `systemctl daemon-reload` on
systemd; it does not enable, start or register the service.

`Configuration/Source/CLI/` is the operator interface onto a running daemon. The
[`Air`][Air] 🪁 binary exposes `Start`, `Status`, `Restart`, `Config`,
`Metrics`, `Logs` and `Debug`. `Config` operations are `Get`, `Set`, `Reload`,
`Show` and `Validate`; `Debug` operations are `DumpState`, `DumpConnections`,
`HealthCheck` and `Diagnostics`. `Root.rs`, `Verb.rs` and `Run.rs` parse and
dispatch the invocation; `CommandTypes.rs` carries the command model;
`OutputFormatter.rs` and `OutputFormat.rs` render replies;
`Configuration/Source/CLI/ResponseTypes/` holds the response DTOs.

`Status`, `Metrics`, `Config Get`/`Set`/`Reload`/`Show`, `Logs` and
`Debug HealthCheck` call the daemon over `gRPC` through `AirServiceProvider`.
`Config Validate`, `Debug DumpState`, `Debug DumpConnections` and
`Debug Diagnostics` run locally. CLI commands resolve the daemon address from
`AIR_DAEMON_ADDRESS`, then the running daemon's state file, then the configured
`gRPC.BindAddress`, then `DefaultBindAddress`. `Restart` calls the `Restart`
RPC: an empty service asks the daemon to shut down and relaunch the same
executable with the same arguments; a named service restarts that service in
place (`authentication`, `updates`, `downloader` stop and restart their
background task, and `indexing` recovers the index store); an unknown service
name is refused.

> [!NOTE]
>
> A hot-reloaded `gRPC.BindAddress` change is applied to the live configuration
> and requests a daemon restart so the server rebinds. If the daemon was started
> with an explicit `--Bind`, that argument still wins on relaunch.

---

## Data Flow 📊

```mermaid
sequenceDiagram
    participant Mountain as Mountain
    participant Air as Air Vine Server
    participant Manager as Update Manager
    participant Server as Update server

    Mountain->>Air: CheckForUpdates(current_version, channel)
    Air->>Manager: CheckForUpdates()
    Manager->>Server: GET {UpdateServerURL}/check?version=...&platform=...&arch=...&channel=...
    Server-->>Manager: UpdateInfo or 204
    Manager-->>Air: Option<UpdateInfo>
    Air-->>Mountain: UpdateCheckResponse {update_available, version, download_url, release_notes}
```

### Update Check Flow 🔄

```text
Mountain calls CheckForUpdates(current_version, channel)
    |
    v
Air Vine server validates current_version and channel
    |
    v
Update Manager reads the live Updates section
    |
    +---> Updates.Enabled is false: return Ok(None)
    |
    v
Update Manager GETs {UpdateServerURL}/check
     with version, platform, architecture and channel
    |
    +---> Server returns 204: no update
    +---> Server returns a manifest: compare versions
    |       reject same/older or below min_compatible_version
    |
    v
Update Manager updates UpdateStatus, records telemetry
and auto-downloads when Updates.AutoDownload is enabled
    |
    v
Air returns UpdateCheckResponse to Mountain
    |
    v
Mountain reads update_available, version, download_url and release_notes
```

> [!NOTE]
>
> The wire names are `CheckForUpdates`, handled by
> `AirVinegRPCService::check_for_updates`. The handler accepts `stable`, `beta`
> and `nightly` channel spellings, defaulting to `stable`; the manager maps
> `insiders` and `preview` to its `UpdateChannel` variants and any other value
> to `Stable`.

### Download with Progress Flow 📥

```text
Mountain calls DownloadUpdate(url, destination_path, checksum)
    |
    v
Air Vine server validates URL, destination directory and checksum
    |
    v
Download Manager runs DownloadFile
    |
    +---> HTTP transfer with retry and circuit breaking
    +---> SHA-256 checksum verification when a checksum is supplied
    +---> On success: returns DownloadResult {path, size, checksum}
    +---> On failure: returns an error response or gRPC status
    |
    v
Air returns DownloadResponse {success, file_path, file_size, checksum}
```

> [!NOTE]
>
> Streaming progress is carried by the `DownloadStream` RPC, whose frames arrive
> as `DownloadStreamResponse` values with `chunk`, `total_size`, `downloaded`,
> `completed` and `error`. The handler validates range support, flushes buffered
> chunks at 8 MiB and reports stream failures in the response `error` field
> rather than as a stream `Status`.

### Apply and Restart Flow 🔁

```text
Mountain calls ApplyUpdate(version, update_path)
    |
    v
Air validates version, path, file existence and non-empty content
    |
    v
Air prepares a rollback marker in the update cache directory
    |
    v
Update Manager VerifyUpdate(path, None) checks file presence and size
    |
    +---> Verification fails: remove marker, return gRPC status
    |
    v
Air returns ApplyUpdateResponse {success: true}
    |
    v
After a two-second delay, Air stops background tasks
    |
    +---> Shutdown failure: attempts PerformRollback (marker check only)
    |
    v
RunDaemon completes graceful shutdown and removes the state file
```

---

## Startup Sequence 🚀

```mermaid
sequenceDiagram
    participant Mountain as Mountain AirStart
    participant Binary as Air Binary
    participant Run as RunDaemon
    participant Server as Vine gRPC server
    participant State as ApplicationState

    Mountain->>Binary: spawn with VINE_AUTH_TOKEN, AIR_GRPC_ADDRESS, AIR_GRPC_BIND_ADDRESS, AIR_LOG_DIR
    Binary->>Run: RunDaemon::Fn on the Tokio runtime
    Run->>Run: parse arguments, validate environment, load and validate configuration
    Run->>State: create shared state and attach health manager
    Run->>Run: start hot-reload watcher and core services
    Run->>Server: bind configured address and register AirService
    Run->>State: write daemon state file
    Mountain->>Server: connect via Vine as air-main
    loop connection monitor every 60 seconds
        Run->>State: sample resource usage and clean stale connections
    end
```

```text
1. Mountain AirStart resolves the Air binary and spawns it detached
   - Sets VINE_AUTH_TOKEN, AIR_GRPC_ADDRESS, AIR_GRPC_BIND_ADDRESS and AIR_LOG_DIR
   - Drains stdout/stderr into Mountain's dev log and reaps the child
   - Connects through Vine as air-main after the server is listenable

2. Air Binary::main() runs RunDaemon on the Tokio runtime
   - Initializes Common::Telemetry for the Air tier
   - Parses the CLI verb; commands run with environment-only logging and exit
   - Validates the environment and configuration
   - Initializes metrics and tracing
   - Loads and validates configuration under a 10-second timeout
   - Initializes logging from the loaded configuration and applies the console gate

3. Air acquires the daemon lock
   - DaemonManager writes a PID file after checking for a live Air process
   - The lock acquisition is bounded at five seconds

4. Air creates ApplicationState and starts hot reload
   - ApplicationState::New seeds service statuses and counters
   - ConfigHotReload watches the configuration file and applies live changes
   - A gRPC.BindAddress change requests a daemon restart

5. Air initializes the core services
   - AuthenticationService, UpdateManager, DownloadManager and FileIndexer
   - Each service is initialized under a 10-second timeout
   - Health checks are registered for authentication, updates, downloader, indexing, grpc and connections

6. Air starts the Vine gRPC server
   - Resolves --Bind, then gRPC.BindAddress, then [::1]:50053
   - Asserts route policy, creates the session token and interceptor, and configures optional TLS
   - Registers AirService and spawns the bind task with shutdown

7. Air starts monitors and background tasks
   - Connection monitor every 60 seconds
   - Health monitor every 30 seconds
   - Authentication, update and downloader background tasks
   - Writes the daemon state file

8. Air waits for SIGINT/SIGTERM or a Restart request
   - Stops the gRPC server with a 30-second timeout
   - Aborts background tasks with a 10-second timeout
   - Stops services, logs final statistics, releases the lock and removes the state file
   - Relaunches the same executable with the same arguments after a restart request
```

> [!IMPORTANT]
>
> Step 1 runs from [`Mountain`][Mountain] ⛰️'s `AirStart` service, gated on the
> `AirIntegration` feature and the `Spawn` environment variable.
> [`Mountain`][Mountain] ⛰️ returns `Ok(())` on every failure path and the
> workbench continues in degraded mode when [`Air`][Air] 🪁 is unavailable.
> [`Air`][Air] 🪁's PID-file lock refuses a second daemon when the PID file
> names a live [`Air`][Air] 🪁 process.

---

## Configuration ⚙️

[`Air`][Air] 🪁 reads TOML configuration, environment overrides and hot reload.
The default configuration file is [`Air`][Air] 🪁.toml under the platform config
directory's [`Air`][Air] 🪁 folder; an explicit `--Config` path overrides it.
`ConfigurationManager::New` sets the environment prefix to `AIR_` and enables
backups in a `.ConfigBackups` directory beside the configuration file when a
parent path exists.

| Section          | Fields and defaults                                                                                                                                                                             |
| ---------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Root             | `SchemaVersion` `1.0.0`, `Profile` `dev`                                                                                                                                                        |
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

The daemon reads these environment variables:

| Variable                                                                             | Read by                                                                                         |
| ------------------------------------------------------------------------------------ | ----------------------------------------------------------------------------------------------- |
| `AIR_GRPC_BIND_ADDRESS`, `AIR_GRPC_MAX_CONNECTIONS`, `AIR_GRPC_REQUEST_TIMEOUT_SECS` | `Configuration/Source/Configuration/ConfigurationManager` environment overrides                 |
| `AIR_AUTH_ENABLED`, `AIR_AUTH_CREDENTIALS_PATH`, `AIR_AUTH_TOKEN_EXPIRATION_HOURS`   | `Configuration/Source/Configuration/ConfigurationManager` environment overrides                 |
| `AIR_UPDATE_ENABLED`, `AIR_UPDATE_AUTO_DOWNLOAD`, `AIR_UPDATE_AUTO_INSTALL`          | `Configuration/Source/Configuration/ConfigurationManager` environment overrides                 |
| `AIR_LOGGING_LEVEL`, `AIR_LOGGING_CONSOLE_ENABLED`                                   | `Configuration/Source/Configuration/ConfigurationManager` environment overrides                 |
| `AIR_LOG_JSON`, `AIR_LOG_FILE`, `AIR_LOG_DIR`                                        | `Configuration/Source/Binary/Support/Logging/ResolveLoggingSettings.rs`                         |
| `AIR_DAEMON_ADDRESS`                                                                 | `Configuration/Source/Binary/Support/Address/ResolveDaemonAddress.rs`                           |
| `RUST_LOG`                                                                           | Logging environment filter; wins over `Logging.Level`                                           |
| `Trace`                                                                              | `Configuration/Source/DevLog.rs`                                                                |
| `LAND_UPDATE_PUBLIC_KEY`                                                             | `Configuration/Source/Updates/Manager/UpdateManager/Methods/Verify/VerifySignature.rs`          |
| `VINE_AUTH_TOKEN`                                                                    | [`Vine`][Vine] 🌿 session token; set by [`Mountain`][Mountain] ⛰️ when spawning [`Air`][Air] 🪁 |
| `MistDNS` (runtime gate)                                                             | `Configuration/Source/HTTP/SecuredClientBuilder.rs` with the `MistDNS` feature                  |

> [!WARNING]
>
> `ConfigurationManager::ApplyEnvironmentOverrides` reads eleven prefixed
> variables: `AIR_GRPC_BIND_ADDRESS`, `AIR_GRPC_MAX_CONNECTIONS`,
> `AIR_GRPC_REQUEST_TIMEOUT_SECS`, `AIR_AUTH_ENABLED`,
> `AIR_AUTH_CREDENTIALS_PATH`, `AIR_AUTH_TOKEN_EXPIRATION_HOURS`,
> `AIR_UPDATE_ENABLED`, `AIR_UPDATE_AUTO_DOWNLOAD`, `AIR_UPDATE_AUTO_INSTALL`,
> `AIR_LOGGING_LEVEL` and `AIR_LOGGING_CONSOLE_ENABLED`. `AIR_LOG_JSON`,
> `AIR_LOG_FILE`, `AIR_LOG_DIR`, `AIR_DAEMON_ADDRESS`, `RUST_LOG`,
> `LAND_UPDATE_PUBLIC_KEY` and `Trace` are read by their own call sites, not by
> the configuration manager.

Hot reload is implemented in `Configuration/Source/Configuration/HotReload.rs`
and its `Config` and `gRPC` children. `ConfigHotReload::New` stores the initial
configuration, hashes it and starts the reload request processor. `Reload`
re-reads the file, applies the same `AIR_*` environment overrides and schema
validation as startup, runs validators in descending priority, returns early
when the hash is unchanged, and otherwise swaps the active configuration,
records the diff and broadcasts a `ConfigChangeEvent`.

It retries up to `max_retries` with exponential backoff and rolls back when
auto-rollback is on. `EnableFileWatching` watches the configuration directory;
each `Manual`, `Signal`, `FileChange` and `Periodic` request is debounced (the
delay is fixed at 500 ms) before `Reload`. History is capped at 1000 records.
`SetValue` refuses a path whose environment variable is set, writes the file and
calls `Reload`.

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

---

## Shim Compatibility 🛡️

| 🟠 Low-Level Shim                              | 🔵 Coverage Shim                   |
| ---------------------------------------------- | ---------------------------------- |
| Tier: `TierShim=Own\|Preempt`                  | Tier: `TierShim=Proxy\|Replace`    |
| Engine prototype hooks                         | Service routing + audit            |
| Error, Emitter, Cancel, Dispose, Async, Timing | IPC SwallowMap, DI proxy, AuditLog |

> This Element supports the Land deep-shim interception system. The shim
> intercepts VS Code engine events at both the JavaScript prototype level (🟠
> orange) and the application service level (🔵 blue). Gated behind `TierShim`
> env var (default: `None` - zero overhead). See the [Shim
> documentation][LandShim].

**Shim Modules:** No shim-specific modules - events routed through
[`Wind`][Wind] 🍃/[`Mountain`][Mountain] ⛰️/[`Cocoon`][Cocoon] 🦋.

---

## Related Documentation 📚

- [Air Deep Dive][AirDeep] - implementation paths, lifecycle, invariants and
  maintenance notes
- [Air README][AirReadme] - documentation index, shape, source map and
  boundaries
- [Cache Architecture][CacheArch] 📦 - process-wide mmap and canonical-path
  caches
- [Common Architecture][CommonArch] 🧑🏻‍🏭 - shared contracts, boundary and
  telemetry
- [Echo Architecture][EchoArch] 📣 - work-stealing task scheduler
- [Mountain Architecture][MountainArch] ⛰️ - main backend application; spawns
  and connects to [`Air`][Air] 🪁
- [Vine Architecture][VineArch] 🌿 - gRPC protocol layer, route policy, session
  token and TLS
- [Mist Architecture][MistArch] 🌫️ - optional local DNS resolver for the HTTP
  client
- [InterComponentProtocol][LandProto] - gRPC protocol specification
- [BuildPipeline][LandBuild] - build pipeline
- [Land Architecture][LandArch] - system architecture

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
[LandShim]:
	https://github.com/CodeEditorLand/Land/blob/Current/Documentation/GitHub/Shim.md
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
[AirLibrary]:
	https://github.com/CodeEditorLand/Air/blob/Current/Configuration/Source/Library.rs
[AirBinary]:
	https://github.com/CodeEditorLand/Air/blob/Current/Configuration/Source/Binary.rs
[AirProto]: https://github.com/CodeEditorLand/Air/blob/Current/Proto/Air.proto
[AirBuild]:
	https://github.com/CodeEditorLand/Air/blob/Current/Configuration/Build.rs
