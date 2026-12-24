# **Air**

**Plane / Owner** - Product plane, owner `Air`: consumes observed/classified
`RouteState` rows and generated contracts; never reads `Research/Keys`, driver
crates or `Research/` artifacts; boundary audited by `Maintain::Boundary`
(`MaintainBoundary` / `ElementBoundary` gates).

<table>
	<tr>
		<td>
			<a href="https://GitHub.Com/CodeEditorLand/Air" target="_blank">
				<picture>
					<source media="(prefers-color-scheme: dark)" srcset="https://img.shields.io/github/last-commit/CodeEditorLand/Air?label=Update&color=black&labelColor=black&logoColor=white&logoWidth=0" />
					<source media="(prefers-color-scheme: light)" srcset="https://img.shields.io/github/last-commit/CodeEditorLand/Air?label=Update&color=white&labelColor=white&logoColor=black&logoWidth=0" />
					<img src="https://img.shields.io/github/last-commit/CodeEditorLand/Air?label=Update&color=black&labelColor=black&logoColor=white&logoWidth=0" alt="Update" title="Update" />
				</picture>
			</a>
			<br />
			<a href="https://GitHub.Com/CodeEditorLand/Air" target="_blank">
				<picture>
					<source media="(prefers-color-scheme: dark)" srcset="https://img.shields.io/github/issues/CodeEditorLand/Air?label=Issue&color=black&labelColor=black&logoColor=white&logoWidth=0" />
					<source media="(prefers-color-scheme: light)" srcset="https://img.shields.io/github/issues/CodeEditorLand/Air?label=Issue&color=white&labelColor=white&logoColor=black&logoWidth=0" />
					<img src="https://img.shields.io/github/issues/CodeEditorLand/Air?label=Issue&color=black&labelColor=black&logoColor=white&logoWidth=0" alt="Issue" title="Issue" />
				</picture>
			</a>
		</td>
		<td>
			<a href="https://github.com/CodeEditorLand/Air" target="_blank">
				<picture>
					<source media="(prefers-color-scheme: dark)" srcset="https://img.shields.io/github/stars/CodeEditorLand/Air?style=flat&label=Star&logo=github&color=black&labelColor=black&logoColor=white&logoWidth=0" />
					<source media="(prefers-color-scheme: light)" srcset="https://img.shields.io/github/stars/CodeEditorLand/Air?style=flat&label=Star&logo=github&color=white&labelColor=white&logoColor=black&logoWidth=0" />
					<img src="https://img.shields.io/github/stars/CodeEditorLand/Air?style=flat&label=Star&logo=github&color=black&labelColor=black&logoColor=white&logoWidth=0" alt="Star" title="Star" />
				</picture>
			</a>
			<br />
			<a href="https://GitHub.Com/CodeEditorLand/Air" target="_blank">
				<picture>
					<source media="(prefers-color-scheme: dark)" srcset="https://img.shields.io/github/downloads/CodeEditorLand/Air/total?label=Download&color=black&labelColor=black&logoColor=white&logoWidth=0" />
					<source media="(prefers-color-scheme: light)" srcset="https://img.shields.io/github/downloads/CodeEditorLand/Air/total?label=Download&color=white&labelColor=white&logoColor=black&logoWidth=0" />
					<img src="https://img.shields.io/github/downloads/CodeEditorLand/Air/total?label=Download&color=black&labelColor=black&logoColor=white&logoWidth=0" alt="Download" title="Download" />
				</picture>
			</a>
		</td>
	</tr>
</table>

The Native Background Daemon for `Land` 🏞️

> **`VS Code` cold-starts slowly because everything initializes fresh each
> launch. Updates require a full restart that kills open terminals and
> in-progress work. There is no mechanism to pre-stage work between sessions.**

_"The next version is already downloaded and verified before you decide to
update. The main window never blocks waiting for a download."_

[![License: CC0-1.0](https://img.shields.io/badge/License-CC0_1.0-lightgrey.svg)](https://github.com/CodeEditorLand/Air/tree/Current/LICENSE)
[<img src="https://editor.land/Image/Rust.svg" width="14" alt="Rust" />](https://www.rust-lang.org/)
[![Crates.io](https://img.shields.io/crates/v/Air.svg)](https://crates.io/crates/Air)
[<img src="https://editor.land/Image/Rust.svg" width="14" alt="Rust" />](https://www.rust-lang.org/)
[![Rust Version](https://img.shields.io/badge/Rust-1.95.0+-orange.svg)](https://www.rust-lang.org/)
[![Edition](https://img.shields.io/badge/Edition-2024-blue.svg)](https://doc.rust-lang.org/edition-guide/rust-2024/index.html)

**[Rust API Documentation](https://rust.documentation.air.editor.land/)** 📖

---

## Overview 📋

**Air** is the lightweight, persistent daemon that powers the background
capabilities of the **Land** Code Editor. While **Mountain** ⛰️ handles the core
application logic and UI, **Air** runs beside it as a `Rust` sidecar process. It
keeps the main editor responsive by offloading updates, large downloads,
cryptographic signing and file indexing.

`VS Code` cold-starts slowly because everything initializes fresh each launch.
Updates require a full restart. **Air** runs as a persistent background process
that survives window closures. It pre-stages updates and keeps a warm file index
across sessions, so the editor is ready the moment you launch it.

**Air is engineered to:**

1. **Serve as the Persistent Background Daemon** - Run as a standalone process
   alongside **Mountain** ⛰️. It survives window closures and keeps background
   services alive across sessions.
2. **Own the Update Lifecycle** - Download, verify and apply updates for
   **Land** without interrupting the user. Updates are staged for the next
   start, with rollback when an install fails.
3. **Offload Heavy Network Operations** - Manage large downloads for extensions,
   language servers and dependencies. Transfers resume after interruption and
   report progress as they run.
4. **Isolate Security-Critical Operations** - Keep signing, secure credential
   storage and authentication token handling inside the daemon. Sensitive logic
   never runs in the main application process.

**Updates arrive before you ask.** **Air** checks the release channels,
downloads and verifies the next version, and stages it. The main window never
blocks waiting for a download.

**Heavy work stays off the main window.** Large downloads resume after a pause
or a dropped connection. The workspace index stays warm between sessions, so
search is ready when the editor opens.

**Sign-in and credentials stay in the daemon.** **Air** owns authentication
sessions, signing keys and stored credentials. The editor asks for a sign-in and
receives a token.

---

## Key Features 🪁

- **`gRPC` Native Communication.**

    All communication with **Mountain** ⛰️ travels over a **Vine** 🌿 `gRPC`
    channel on `[::1]:50053`. The protocol is strongly typed with `protobuf`
    contracts and streams progress events.

- **Self-Contained Daemon Lifecycle.**

    **Air** runs as an independent process with a PID-file singleton check. It
    shuts down gracefully on `SIGTERM`/`SIGINT`, survives window closures and
    can generate systemd, launchd and Windows service files.

- **Resilient Update Engine.**

    **Air** checks the `Stable`, `Insiders` and `Preview` channels, downloads
    updates in resumable chunks and verifies checksums and optional Ed25519
    signatures. `LAND_UPDATE_PUBLIC_KEY` holds the base64 public key: a manifest
    signature is verified on download, apply and `VerifyUpdate`, and a signed
    package fails closed when the key is unset and refuses an invalid base64 key
    or signature; a manifest with no signature skips signature verification.
    `CheckForUpdates` updates status and logs but emits no push event (callers
    read the RPC reply/`GetStatus`). A staged install rolls back when the
    platform install fails.

- **Isolated Security Boundaries.**

    Signing, authentication and credential storage run inside the daemon. Stored
    passwords are encrypted with AES-256-GCM, and the security module adds rate
    limiting, checksum verification and an audit log.

- **Real-Time File Indexing.**

    The daemon keeps a persistent index of files and symbols. Symbol extraction
    covers `Rust` and `TypeScript`, file-system watching updates it as you work,
    and fuzzy search queries the whole workspace.

- **Observability by Default.**

    Structured `JSON` logs carry trace IDs. `OpenTelemetry`-compatible tracing
    and `Prometheus`-compatible metrics report latency, success rates and
    resource use. `Logging/` adds structured entries, rotation configuration,
    sensitive-data filtering and a context logger. Health checks use
    `HealthCheckConfig` thresholds (30 s interval, 100 history records, 3
    consecutive failures, 5000 ms response threshold, auto recovery on, 60 s
    recovery timeout), four degradation levels and resource warnings.

- **CLI, Configuration and Resource Limits.**

    The `Air` binary exposes `Start`, `Status`, `Restart`, `Config`, `Metrics`,
    `Logs` and `Debug` verbs, with `Config`/`Debug` operations and JSON output
    where supported. `Start` honors `--Bind` first, then the configured
    `gRPC.BindAddress`, then `[::1]:50053`; the daemon writes a state file
    (`<config_dir>/Air/daemon-state.json`) so CLI commands find a daemon started
    with custom flags. `Restart` calls the `Restart` RPC, which asks the daemon
    to shut down and relaunch the same executable; per-service restart is not
    supported. `Configuration/` loads TOML with schema validation, env overrides
    and hot reload: the daemon watches the configuration file and applies live
    changes to `ApplicationState` and to the services that re-read it
    (downloader cache/HTTP timeout, updater channel/interval, authentication
    credentials path). Logging and bind-address changes take effect on restart.
    `ApplicationState` tracks `ResourceUsage` and stored resource limits;
    `SetResourceLimits` keeps an omitted cap unchanged, `CheckResourceLimits`
    compares the current usage with the caps (including a 10-connection
    Mountain-client ceiling), and limits are checked only when asked - no
    background sampler enforces them.

- **Plugin Runtime Limits.**

    A plugin is a directory with a `plugin.json` manifest. Native executable
    entries (a Windows `.exe` or a Unix file with an execute bit) run as child
    processes; JavaScript/TypeScript (`.js`/`.mjs`/`.cjs`/`.ts`/`.mts`/`.cts`),
    `.wasm`, batch and other non-executable entries are manifest-only and their
    lifecycle hooks refuse explicitly, because Air has no script or WASM plugin
    runtime. A spawned plugin is not OS-sandboxed (`PluginSandboxConfig` is
    advisory), crash detection is pull-based on `GetState`/`OnLoad`/`OnStart`,
    and inter-plugin messages are refused by the trait default.

- **Resilience Everywhere.**

    Network calls retry with exponential backoff and can be isolated by circuit
    breakers, bulkheads and timeouts. Concurrency stays bounded so one slow
    service cannot starve the rest.

---

## Core Architecture Principles 🏗️

| Principle                      | Description                                                                                                                          | Key Components                                                             |
| ------------------------------ | ------------------------------------------------------------------------------------------------------------------------------------ | -------------------------------------------------------------------------- |
| **Sidecar Isolation**          | Run as a standalone daemon process, surviving independently of the main window lifecycle for persistent background operations.       | `Configuration/Source/Daemon/`, `Configuration/Source/Binary.rs`, PID lock |
| **`gRPC` IPC Boundary**        | Use **Vine** 🌿 (`tonic`-based `gRPC`) for all communication with **Mountain** ⛰️, ensuring a high-performance and well-defined API. | `Configuration/Source/Vine/`, `Proto/Air.proto`, `OUT_DIR/air.rs` bindings |
| **Service Modularity**         | Each capability (updates, downloads, auth, indexing) lives in its own module with independent startup and health monitoring.         | `Updates/`, `Downloader/`, `Authentication/`, `Indexing/` under `Source/`  |
| **Resilience by Default**      | Wrap all network operations in retry-with-backoff, circuit breakers, bulkheads, and timeouts via the shared `Resilience/` library.   | `Configuration/Source/Resilience/`, `Configuration/Source/HealthCheck/`    |
| **Secure Credential Handling** | Never expose raw secrets; store credentials with AEAD encryption (`ring`), enforce key rotation, and audit all access.               | `Configuration/Source/Security/`, `Configuration/Source/Authentication/`   |

---

## System Architecture 🏗️

```mermaid
graph LR
    classDef mountain fill:#f0d0ff,stroke:#9b59b6,stroke-width:2px,color:#2c0050;
    classDef air      fill:#e0f4ff,stroke:#2471a3,stroke-width:2px,color:#001040;
    classDef external fill:#ebebeb,stroke:#888,stroke-width:1px,stroke-dasharray:5 5,color:#333;
    classDef infra    fill:#fff3c0,stroke:#f39c12,stroke-width:1px,stroke-dasharray:5 5,color:#5a3e00;

    subgraph MOUNTAIN["Mountain ⛰️ - Main Application"]
        MountainIPC["Mountain gRPC client delegates heavy tasks"]:::mountain
    end

    subgraph AIR["Air 🪁 - Persistent Background Daemon (::1:50053)"]
        direction TB
        subgraph COMM["Vine/ - gRPC Transport"]
            VineServer["Vine/Server.rs - gRPC service (Vine/Generated.rs includes OUT_DIR/air.rs)"]:::air
        end
        subgraph CORE["Core Services"]
            Updates["Updates/ - version check, download, verify, staged install, rollback"]:::air
            Downloader["Downloader/ - parallel chunks, rate-limit, resume, retry"]:::air
            Auth["Authentication/ - token mgmt, AEAD encrypt, key rotation"]:::air
            Indexing["Indexing/ - file index, symbol extract, FS watch, search"]:::air
        end
        subgraph INFRA["Infrastructure"]
            Health["HealthCheck/ - Alive/Responsive/Functional, auto-recovery"]:::infra
            Resilience["Resilience/ - retry backoff, circuit breaker, bulkhead"]:::infra
            Metrics["Metrics/ - Prometheus-compatible, latency, success rate"]:::infra
            Security["Security/ - AES-GCM, checksum, audit"]:::infra
            Daemon["Daemon/ - PID lock, singleton enforce"]:::air
        end

        VineServer --> Updates
        VineServer --> Downloader
        VineServer --> Auth
        VineServer --> Indexing
        Updates --> Resilience
        Downloader --> Resilience
    end

    subgraph EXTERNAL["External ☁️"]
        UpdateSrv["Update servers / extension registry"]:::external
    end

    MountainIPC -- gRPC :50053 --> VineServer
    Updates -- fetches --> UpdateSrv
    Downloader -- downloads --> UpdateSrv
```

**Connection paths:**

| Path                                    | Protocol                                                  | Use Case                                    |
| --------------------------------------- | --------------------------------------------------------- | ------------------------------------------- |
| **Mountain** ⛰️ → **Air** 🪁 via `gRPC` | `protobuf` over `gRPC` on port 50053                      | Delegate updates, downloads, indexing, auth |
| **Air** 🪁 → External via `HTTP`        | `HTTPS` with optional `Mist` 🌫️ DNS isolation (`MistDNS`) | Update servers, extension registries        |

---

## Key Components 🧩

| Component          | Path                                     | Description                                                                                                                   |
| ------------------ | ---------------------------------------- | ----------------------------------------------------------------------------------------------------------------------------- |
| Binary Entry Point | `Configuration/Source/Binary.rs`         | Entry point: argument parsing, logging init, signal handling, server startup, graceful shutdown                               |
| Library Root       | `Configuration/Source/Library.rs`        | Module declarations, constants (`Version`, `DefaultBindAddress`, `DefaultConfigFile`, `ProtocolVersion`), `AirError`          |
| Element Assembly   | `Configuration/Source/Assembly.rs`       | `Compositional::Element_Assembly!` declaration: 8 materials, requires `clock`/`socket`, provides `daemon`                     |
| Development Log    | `Configuration/Source/DevLog.rs`         | `dev_log!`/`otel_span!` macros delegating to `Console::DevLog` and `Console::Telemetry`                                       |
| Template           | `Source/Template.rs`                     | Element index card rendered with Topcoat's `view!`                                                                            |
| Daemon Lifecycle   | `Configuration/Source/Daemon/`           | Singleton enforcement, PID locking, service files, platform-native integration                                                |
| CLI Interface      | `Configuration/Source/CLI/`              | Command-line parsing, output formatting and daemon client for diagnostics                                                     |
| `gRPC` Client      | `Configuration/Source/Client/`           | Typed `AirClient` methods and `AirServiceProvider` implementations for callers                                                |
| `gRPC` Protocol    | `Configuration/Source/Vine/`             | `Generated.rs` includes `OUT_DIR/air.rs`; `Server.rs` implements the 17 `AirService` RPCs; `Error.rs`                         |
| Application State  | `Configuration/Source/ApplicationState/` | Central coordination (connections, service states, telemetry, resources)                                                      |
| Configuration      | `Configuration/Source/Configuration/`    | `TOML` config loading with schema validation, env overrides, hot reload                                                       |
| Updates            | `Configuration/Source/Updates/`          | Version checking, download, verification, staged install, rollback                                                            |
| Downloader         | `Configuration/Source/Downloader/`       | Parallel downloads, chunk transfers, rate limiting, resume capability                                                         |
| Authentication     | `Configuration/Source/Authentication/`   | Token management, credential storage and AES-256-GCM encryption                                                               |
| Indexing Engine    | `Configuration/Source/Indexing/`         | File index, symbol extraction, scanning, persistent storage, FS watch                                                         |
| Health Check       | `Configuration/Source/HealthCheck/`      | Multi-level health monitoring (alive, responsive, functional) with auto-recovery                                              |
| Logging            | `Configuration/Source/Logging/`          | Structured `JSON` logging with trace-ID propagation, rotation, sensitive data filtering                                       |
| Metrics            | `Configuration/Source/Metrics/`          | `Prometheus`-compatible metrics (latency, success rate, resource usage)                                                       |
| Resilience         | `Configuration/Source/Resilience/`       | Retry with exponential backoff, circuit breaker, bulkhead, timeout management                                                 |
| Security           | `Configuration/Source/Security/`         | Checksum verification, rate limiting, audit subsystem                                                                         |
| Tracing            | `Configuration/Source/Tracing/`          | Distributed tracing with sampling, span events, context propagation                                                           |
| HTTP Client        | `Configuration/Source/HTTP.rs`           | Secure HTTP client; custom DNS via `Mist` 🌫️ only with the `MistDNS` feature and `MistDNS=Enabled`, `TLS`, timeout management |
| Plugin System      | `Configuration/Source/Plugins/`          | Plugin discovery, loading, sandboxing, event bus, and capability management                                                   |

### Startup, Arguments and Signals ⚙️

There is no separate `Initialize/` module: startup, argument parsing, config
loading, logging initialization and signal handling all live in
[`Configuration/Source/Binary.rs`](https://github.com/CodeEditorLand/Air/tree/Current/Configuration/Source/Binary.rs).

| Unit                             | Entry point               | Responsibility                                                                                                                                               |
| -------------------------------- | ------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| `Configuration/Source/Binary.rs` | `ParseArguments()`        | Parses daemon flags (`--Config`/`-c`, `--Bind`/`-b`) or dispatches a CLI subcommand                                                                          |
| `Configuration/Source/Binary.rs` | `InitializeLogging()`     | Installs the structured logger from `AIR_LOG_JSON`/`AIR_LOG_FILE`/`AIR_LOG_DIR`, `RUST_LOG`, and the configured `Logging.FilePath`/`Level`/rotation settings |
| `Configuration/Source/Binary.rs` | `WaitForShutdownSignal()` | Awaits `SIGINT`/`SIGTERM`, then drains in-flight work, stops services, releases the daemon lock                                                              |
| `Configuration/Source/Binary.rs` | bind-address validation   | Uses `--Bind`, then configured `gRPC.BindAddress`, then `DefaultBindAddress` (`[::1]:50053`); logs **Cocoon**'s port (`50052`) for reference                 |

> [!NOTE]
>
> The daemon binds the configured `gRPC.BindAddress` (default `[::1]:50053`)
> unless `--Bind` overrides it; port `50052` belongs to **Cocoon** and is only
> logged for reference.

### Development Logging 🔍

[`Configuration/Source/DevLog.rs`](https://github.com/CodeEditorLand/Air/tree/Current/Configuration/Source/DevLog.rs)
is a tag-filtered development logger driven by the `Trace` environment variable.
It is silent by default - an unset `Trace` produces no output at all, which is
what keeps a background daemon quiet. The same tag vocabulary works across
**Mountain** ⛰️, **Air** 🪁, and the `TypeScript` side, and `Trace=short`
additionally aliases long app-data paths to `$APP` and collapses consecutive
duplicates with an `(x14)` suffix.

The macros delegate to the shared **Console** crate: `dev_log!` checks
`Console::DevLog::Filter::IsEnabled::Fn(Tag)` before calling
`Console::DevLog::Write::Fn::Fn(Tag, ...)`, and `NowNano()` calls
`Console::Telemetry::Emit::Timestamp::Fn()`. `EmitOTLPSpan` calls
`Console::Telemetry::Emit::Traces::Span_Gated::Fn(...)` but returns immediately outside debug
builds, so OTLP span export is debug-only.

Representative tags include `lifecycle`, `grpc`, `indexing`, `http`, `daemon`,
`security`, `metrics`, `resilience`, `update`, `vfs`, `ipc`, `config`,
`storage`, `extensions`, `air`, and `bootstrap`.

**`Terminal`**

```sh
Trace=lifecycle,grpc ./Air     # only lifecycle + gRPC
Trace=short ./Air              # everything, compressed + deduped
```

> [!NOTE]
>
> `DevLog` also exposes the `otel_span!` macro, which emits a span through
> `Console::Telemetry::Emit::Traces::Span_Gated::Fn` in debug builds only.

### Protocol Bindings 🧬

Bindings are not checked into the source tree.
[`Configuration/Build.rs`](https://github.com/CodeEditorLand/Air/tree/Current/Configuration/Build.rs)
runs `tonic_prost_build` over `Proto/Air.proto` and emits `air.rs` into Cargo's
`OUT_DIR`, producing both the client and server halves of `AirService` - the 16
RPCs covering authentication, updates, downloads, indexing, status, resources,
and configuration.

`Configuration/Source/Vine/Generated.rs` includes the generated file:

```rust
pub mod air {
    include!(concat!(env!("OUT_DIR"), "/air.rs"));
}
```

> [!WARNING]
>
> There is no `Source/Vine/Generated/` directory and no hand-written binding -
> change `Proto/Air.proto` and rebuild instead.

---

## Project Structure 🗺️

```text
Element/Air/
├── Cargo.toml
├── Configuration/
│   ├── Build.rs                          # Version + tonic-prost codegen into OUT_DIR/air.rs
│   └── Source/
│       ├── Library.rs                    # Crate root, constants, AirError, Utility
│       ├── Binary.rs                     # Daemon entry: args, logging, signals, startup
│       ├── Assembly.rs                   # Compositional::Element_Assembly! declaration
│       ├── DevLog.rs                     # dev_log! / otel_span! over Console
│       ├── Template.rs                   # Crate-specific lexemes
│       ├── HTTP.rs                       # Mist-backed HTTP client builders
│       ├── ApplicationState.rs
│       │   ├── ApplicationState.rs
│       │   ├── ConnectionHealthReport.rs
│       │   ├── ConnectionInfo.rs
│       │   ├── ConnectionType.rs
│       │   ├── PerformanceMetrics.rs
│       │   ├── RequestState.rs
│       │   ├── RequestStatus.rs
│       │   ├── ResourceUsage.rs
│       │   └── ServiceStatus.rs
│       ├── Authentication.rs
│       │   ├── AuthenticationService.rs
│       │   ├── AuthSession.rs
│       │   ├── CredentialsStore.rs
│       │   └── CryptoKeys.rs
│       ├── CLI.rs
│       │   ├── CommandTypes.rs
│       │   │   ├── Command.rs
│       │   │   ├── ConfigCommand.rs
│       │   │   ├── DebugCommand.rs
│       │   │   ├── DiagnosticLevel.rs
│       │   │   ├── PermissionLevel.rs
│       │   │   └── ValidationResult.rs
│       │   ├── OutputFormat.rs
│       │   ├── OutputFormatter.rs
│       │   ├── ResponseTypes.rs
│       │   │   ├── ConfigResponse.rs
│       │   │   ├── ConnectionInfo.rs
│       │   │   ├── DaemonState.rs
│       │   │   ├── HealthCheckResponse.rs
│       │   │   ├── LogEntry.rs
│       │   │   ├── MetricsResponse.rs
│       │   │   ├── ServiceHealth.rs
│       │   │   ├── ServiceHealthDetail.rs
│       │   │   ├── ServiceMetrics.rs
│       │   │   ├── ServiceStatus.rs
│       │   │   └── StatusResponse.rs
│       │   └── Test.rs
│       ├── Client.rs
│       │   ├── AirClient.rs
│       │   │   ├── AirMetrics.rs
│       │   │   ├── AirStatus.rs
│       │   │   ├── ApplyUpdate.rs
│       │   │   ├── Authenticate.rs
│       │   │   ├── CheckForUpdates.rs
│       │   │   ├── DownloadFile.rs
│       │   │   ├── DownloadStream.rs
│       │   │   ├── DownloadStreamChunk.rs
│       │   │   ├── DownloadStreamRPC.rs
│       │   │   ├── DownloadUpdate.rs
│       │   │   ├── ExtendedFileInfo.rs
│       │   │   ├── FileInfo.rs
│       │   │   ├── FileResult.rs
│       │   │   ├── GetConfiguration.rs
│       │   │   ├── GetFileInfo.rs
│       │   │   ├── GetMetrics.rs
│       │   │   ├── GetResourceUsage.rs
│       │   │   ├── GetStatus.rs
│       │   │   ├── HealthCheck.rs
│       │   │   ├── IndexFiles.rs
│       │   │   ├── IndexInfo.rs
│       │   │   ├── ResourceUsage.rs
│       │   │   ├── SearchFiles.rs
│       │   │   ├── SetResourceLimits.rs
│       │   │   ├── UpdateConfiguration.rs
│       │   │   └── UpdateInfo.rs
│       │   └── AirServiceProvider.rs
│       │       ├── ApplyUpdate.rs
│       │       ├── Authenticate.rs
│       │       ├── CheckForUpdates.rs
│       │       ├── DownloadFile.rs
│       │       ├── DownloadStream.rs
│       │       ├── DownloadUpdate.rs
│       │       ├── GetConfiguration.rs
│       │       ├── GetFileInfo.rs
│       │       ├── GetMetrics.rs
│       │       ├── GetResourceUsage.rs
│       │       ├── GetStatus.rs
│       │       ├── IndexFiles.rs
│       │       ├── SearchFiles.rs
│       │       ├── SetResourceLimits.rs
│       │       └── UpdateConfiguration.rs
│       ├── Configuration.rs
│       │   ├── AirConfiguration.rs
│       │   ├── ConfigurationManager.rs
│       │   ├── HotReload.rs
│       │   ├── Schema.rs
│       │   └── Test.rs
│       ├── Daemon.rs
│       │   ├── DaemonManager.rs
│       │   ├── DaemonStatus.rs
│       │   ├── ExitCode.rs
│       │   ├── Platform.rs
│       │   └── PlatformInfo.rs
│       ├── Downloader.rs
│       │   ├── DownloadManager.rs
│       │   ├── RateLimit.rs
│       │   └── Type.rs
│       ├── HealthCheck.rs
│       │   ├── DegradationLevel.rs
│       │   ├── HealthCheckConfig.rs
│       │   ├── HealthCheckLevel.rs
│       │   ├── HealthCheckManager.rs
│       │   ├── HealthCheckRecord.rs
│       │   ├── HealthCheckResponse.rs
│       │   ├── HealthStatistics.rs
│       │   ├── HealthStatus.rs
│       │   ├── PerformanceIndicators.rs
│       │   ├── RecoveryAction.rs
│       │   ├── RecoveryActionType.rs
│       │   ├── RecoveryTrigger.rs
│       │   ├── ResourceWarning.rs
│       │   ├── ResourceWarningType.rs
│       │   ├── ServiceHealth.rs
│       │   └── WarningSeverity.rs
│       ├── Indexing.rs
│       │   ├── Background.rs
│       │   ├── FileIndexer.rs
│       │   ├── IndexResult.rs
│       │   ├── Language.rs
│       │   │   ├── ParseRust.rs
│       │   │   └── ParseTypeScript.rs
│       │   ├── Process.rs
│       │   │   ├── ExtractSymbols.rs
│       │   │   └── ProcessContent.rs
│       │   ├── Scan.rs
│       │   │   ├── ScanDirectory.rs
│       │   │   └── ScanFile.rs
│       │   ├── State.rs
│       │   │   ├── CreateState.rs
│       │   │   └── UpdateState.rs
│       │   ├── Store.rs
│       │   │   ├── QueryIndex.rs
│       │   │   ├── StoreEntry.rs
│       │   │   └── UpdateIndex.rs
│       │   └── Watch.rs
│       ├── Logging.rs
│       │   ├── ContextLogger.rs
│       │   ├── LogContext.rs
│       │   ├── LogManager.rs
│       │   ├── LogRotationConfig.rs
│       │   ├── SensitiveDataConfig.rs
│       │   ├── SensitiveDataFilter.rs
│       │   └── StructuredLogEntry.rs
│       ├── Metrics.rs
│       │   ├── AggregationValidator.rs
│       │   ├── GetMetrics.rs
│       │   │   ├── Initialize.rs
│       │   │   └── Instance.rs
│       │   ├── MetricGuard.rs
│       │   ├── MetricsCollector.rs
│       │   ├── MetricsData.rs
│       │   └── MinMaxUpdate.rs
│       ├── Plugins.rs
│       │   ├── APIVersion.rs
│       │   ├── EventBus.rs
│       │   ├── Plugin.rs
│       │   ├── PluginCapability.rs
│       │   ├── PluginDependency.rs
│       │   ├── PluginDiscoveryResult.rs
│       │   ├── PluginHooks.rs
│       │   ├── PluginInfo.rs
│       │   ├── PluginLoader.rs
│       │   ├── PluginManager.rs
│       │   ├── PluginManifest.rs
│       │   ├── PluginMessage.rs
│       │   ├── PluginMetadata.rs
│       │   ├── PluginPermission.rs
│       │   ├── PluginRegistry.rs
│       │   ├── PluginSandboxConfig.rs
│       │   ├── PluginSandboxManager.rs
│       │   ├── PluginState.rs
│       │   ├── PluginValidationResult.rs
│       │   └── Test.rs
│       ├── Resilience.rs
│       │   ├── BulkheadConfig.rs
│       │   ├── BulkheadExecutor.rs
│       │   ├── BulkheadStatistics.rs
│       │   ├── CircuitBreaker.rs
│       │   ├── CircuitBreakerConfig.rs
│       │   ├── CircuitEvent.rs
│       │   ├── CircuitState.rs
│       │   ├── CircuitStatistics.rs
│       │   ├── ResilienceOrchestrator.rs
│       │   ├── Retry.rs
│       │   ├── Test.rs
│       │   └── Timeout.rs
│       ├── Security.rs
│       │   ├── ChecksumVerifier.rs
│       │   ├── RateLimitConfig.rs
│       │   ├── RateLimiter.rs
│       │   ├── RateLimitStatus.rs
│       │   ├── SecureBytes.rs
│       │   ├── SecureStorage.rs
│       │   ├── SecurityAuditor.rs
│       │   ├── SecurityEvent.rs
│       │   ├── SecurityEventType.rs
│       │   ├── SecuritySeverity.rs
│       │   ├── Test.rs
│       │   └── TokenBucket.rs
│       ├── Tracing.rs
│       │   ├── PropagationContext.rs
│       │   ├── SamplingConfig.rs
│       │   ├── SpanEvent.rs
│       │   ├── SpanStatus.rs
│       │   ├── TraceGenerator.rs
│       │   │   ├── Get.rs
│       │   │   ├── Initialize.rs
│       │   │   └── Instance.rs
│       │   ├── TraceMetadata.rs
│       │   ├── TraceSpan.rs
│       │   ├── TraceStatistics.rs
│       │   └── TraceStatus.rs
│       ├── Updates.rs
│       │   ├── ChecksumUtil.rs
│       │   ├── DownloadSession.rs
│       │   ├── InstallationStatus.rs
│       │   ├── PackageFormat.rs
│       │   ├── PlatformConfig.rs
│       │   ├── PlatformDetect.rs
│       │   ├── PlatformMetadata.rs
│       │   ├── RollbackHistory.rs
│       │   ├── RollbackState.rs
│       │   ├── Type.rs
│       │   ├── UpdateChannel.rs
│       │   ├── UpdateInfo.rs
│       │   ├── UpdateManager.rs
│       │   ├── UpdateStatus.rs
│       │   ├── UpdateTelemetry.rs
│       │   └── VersionCompare.rs
│       └── Vine.rs
│           ├── Error.rs
│           ├── Generated.rs              # includes OUT_DIR/air.rs
│           └── Server.rs
├── Proto/
│   └── Air.proto                         # 17 RPCs of AirService
├── Source/
│   └── Template.rs                       # Element index card source
├── Test/
│   └── Assembly.rs                       # Compositional::Element_Assembly_Test!
└── Documentation/
    ├── GitHub/
    │   ├── Architecture.md
    │   └── DeepDive.md
    └── Rust/
        └── doc/                          # Cargo doc output
```

---

## In the Land Project 🔌

**Air** 🪁 is the persistent background daemon for the Land ecosystem. It
communicates with **Mountain** ⛰️ via **Vine** 🌿 (`gRPC`) on port `[::1]:50053`
and uses **Mist** 🌫️ for DNS isolation on its HTTP client when the `MistDNS`
feature is compiled and `MistDNS=Enabled` (otherwise plain system DNS).

| Role                | Details                                                                                        |
| ------------------- | ---------------------------------------------------------------------------------------------- |
| **Daemon Process**  | Persistent executable that runs independently of the main window, even after the window closes |
| **Server Host**     | Hosts a local `gRPC` server on `[::1]:50053` to accept commands from **Mountain** ⛰️           |
| **Update Delegate** | Sole authority for modifying installation files of the parent application                      |
| **Signer**          | Handles cryptographic signing of artifacts and secure token storage for user login             |
| **Traffic Manager** | Proxy/downloader that keeps large network operations off the main renderer process             |
| **File Indexer**    | Maintains a persistent file index with symbol extraction and fast search across the workspace  |
| **Health Monitor**  | Periodically checks all service health with automatic recovery and degradation tracking        |

### Integration 🔗

| Consumer          | How Air Is Used                                                                                                                              |
| ----------------- | -------------------------------------------------------------------------------------------------------------------------------------------- |
| **Mountain** ⛰️   | Spawns the daemon and calls the 17 `AirService` RPCs over the configured address (default `[::1]:50053`); `Client/` provides a typed client. |
| **Vine** 🌿       | Supplies the `tonic` `gRPC` layer; `Proto/Air.proto` is this repository's own contract.                                                      |
| **Mist** 🌫️       | Provides the optional DNS resolver for `Configuration/Source/HTTP.rs` (`MistDNS` feature + `MistDNS=Enabled`).                               |
| **Cocoon** 🦋     | Neighbouring `gRPC` service on port `50052`; Air logs that port at startup for reference.                                                    |
| **Common** 🧑🏻‍🏭     | Shared workspace types and abstractions.                                                                                                     |
| **Console**       | Shared dev-log filter (`Console::DevLog`) and telemetry exporter (`Console::Telemetry`).                                                     |
| **Compositional** | Build directives (`Configuration/Build.rs`) and `Compositional::Element_Assembly!` in `Assembly.rs`.                                         |

### Port Allocation 🌐

| Process       | Port    | Protocol                                 | Purpose                                        |
| ------------- | ------- | ---------------------------------------- | ---------------------------------------------- |
| **Air** 🪁    | `50053` | **Vine** 🌿 / `Proto/Air.proto` (`gRPC`) | Daemon services - updates, downloads, indexing |
| **Cocoon** 🦋 | `50052` | `Proto/Vine.proto` (`gRPC`)              | VS Code extension hosting                      |

`Proto/Air.proto` is this repository's own contract and generates the daemon's
service surface. `Proto/Vine.proto` is **not** a file in this repository - it
lives in the
[**Vine** 🌿 repository](https://github.com/CodeEditorLand/Vine/tree/Current/Proto/Vine.proto)
and is named here only to identify what occupies the neighbouring port.

`Air` is part of the networking/IPC connectivity stack alongside **Mist** 🌫️
(DNS isolation) and **Vine** 🌿 (`gRPC` protocol layer).

### Elements `Air` Does Not Talk To 🚫

The remaining Elements sit outside the daemon's runtime path. **Air** neither
imports them nor opens a socket to them, and they are listed here so the
boundary is explicit rather than merely unmentioned:

| Element         | Responsibility                                                 | Relationship to **Air** 🪁                                      |
| --------------- | -------------------------------------------------------------- | --------------------------------------------------------------- |
| **Cache** 📦    | Process-wide caching primitives                                | Runs inside **Mountain** ⛰️, not the daemon                     |
| **Maintain** 💪🏻 | Build system, dead-code eliminator and development runner      | Build-time only - never linked into the daemon binary           |
| **Rest** ⛱️     | `JS` bundler configuration                                     | Build-time only - no runtime surface                            |
| **Sky** 🌌      | `Astro`-based UI component layer                               | Renders in the window; reaches **Air** only via **Mountain** ⛰️ |
| **Wind** 🍃     | `Electron`→`Tauri` compatibility layer                         | Peer layer on the `TypeScript` side                             |
| **Worker** 🍩   | Service worker - asset caching, offline support, dynamic `CSS` | Browser-context worker, unrelated to the native daemon          |

> [!NOTE]
>
> This table is a boundary statement: everything above is deliberately absent
> from the daemon's dependency graph in `Cargo.toml`.

Typical usage flow:

1. **Spawn:** **Mountain** ⛰️ detects if **Air** 🪁 is running. If not, it
   spawns the binary.
2. **Connect:** **Mountain** ⛰️ establishes a **Vine** 🌿 (`gRPC`) connection to
   **Air** 🪁's local port `[::1]:50053`.
3. **Delegate:** When a user requests an update or large download,
   **Mountain** ⛰️ sends a command to **Air** 🪁 and immediately returns control
   to the user.
4. **Monitor:** **Air** 🪁 emits progress events over the same `gRPC` stream to
   update the UI status bars.

---

## Getting Started 🚀

### Prerequisites 📦

- **`Rust`** 1.85 or later (edition 2024)
- A Protocol Buffer compiler (`protoc`) for `tonic-prost-build` in
  `Configuration/Build.rs`

### Build 📦

```bash
cd Element/Air
cargo build --release
cargo build -p Air
```

### Test 🧪

```bash
# Run the Air assembly declaration test
cargo test -p Air --test Assembly

# Run the in-crate unit tests
cargo test -p Air

# Run with logging
RUST_LOG=debug cargo test -p Air
```

### CLI 📟

```sh
cd Element/Air

# Start the daemon with the default bind address [::1]:50053
cargo run -p Air
cargo run -p Air -- Start

# Start the daemon with an explicit config file and bind address
cargo run -p Air -- Start --Config ./Air.toml --Bind '[::1]:50053'

# Status: inspect the running daemon
cargo run -p Air -- Status [--Service <name>] [--Verbose] [--JSON]

# Restart the whole daemon (a named --Service is refused)
cargo run -p Air -- Restart [--Service <name>] [--Force]

# Config: read, write, reload, show or validate configuration
cargo run -p Air -- Config Get --Key <key>
cargo run -p Air -- Config Set --Key <key> --Value <value>
cargo run -p Air -- Config Reload [--Validate]
cargo run -p Air -- Config Show [--JSON]
cargo run -p Air -- Config Validate [--Path <file>]

# Metrics and logs
cargo run -p Air -- Metrics [--JSON] [--Service <name>]
cargo run -p Air -- Logs [--Service <name>] [--Tail <n>] [--Filter <text>] [--Follow]

# Debug: dump state, dump connections, health check or diagnostics
cargo run -p Air -- Debug DumpState [--Service <name>] [--JSON]
cargo run -p Air -- Debug DumpConnections [--Format <fmt>]
cargo run -p Air -- Debug HealthCheck [--Verbose] [--Service <name>]
cargo run -p Air -- Debug Diagnostics --Level Basic|Extended|Full

# Help and version
cargo run -p Air -- --help
cargo run -p Air -- --version
```

All verbs are wired: `Status`, `Metrics`, `Config Get`/`Set`/`Reload`/`Show`,
`Logs` and `Debug HealthCheck` call the daemon over `gRPC`, while
`Config Validate`, `Debug DumpState`, `Debug DumpConnections` and
`Debug Diagnostics` run locally. CLI commands connect to `AIR_DAEMON_ADDRESS`,
then the running daemon's state file, then the configured `gRPC.BindAddress`.
`Restart` calls the `Restart` RPC: it relaunches the whole daemon with the same
arguments; a named `--Service` is refused with an honest error.

### As a Library 📦

```rust
use Air::{
    Configuration::ConfigurationManager,
    DefaultBindAddress,
    Version,
};

// Load the daemon configuration through the shared manager
let Manager = ConfigurationManager::New(None)?;
let Config = Manager.LoadConfiguration().await?;

println!("Air {} configured; bind {}", Version, DefaultBindAddress);
```

```rust
use Air::dev_log;

// Tag-filtered development logging controlled by the Trace variable
dev_log!("lifecycle", "Air daemon starting");
```

### Available Features ⚙️

| Feature    | Description                                                                                  |
| ---------- | -------------------------------------------------------------------------------------------- |
| `default`  | Empty; no optional subsystem is compiled in by default                                       |
| `appimage` | Gates Linux `AppImage` package handling in `Configuration/Source/Updates/Manager/UpdateManager.rs` |
| `deb`      | Gates Linux `Debian` package handling in `Configuration/Source/Updates/Manager/UpdateManager.rs`   |
| `rpm`      | Gates Linux `RPM` package handling in `Configuration/Source/Updates/Manager/UpdateManager.rs`      |
| `MistDNS`  | Compiles Mist's `DNS` feature and attaches `Mist::Resolver::Loopback` when `MistDNS=Enabled` |

### Build with Features 📦

```bash
# Default features (none)
cargo build --release

# All features
cargo build --release --all-features

# Linux package handling
cargo build --release --features "appimage,deb,rpm"
```

> [!NOTE]
>
> Only `appimage`, `deb`, `rpm` and `MistDNS` change the compiled code.

### Key Dependencies 🧩

| Crate / Package                                     | Purpose                                                         |
| --------------------------------------------------- | --------------------------------------------------------------- |
| `tonic`, `prost`, `tonic-prost`                     | `gRPC` server/client and Protocol Buffer code generation        |
| **Vine** 🌿                                         | Workspace `gRPC` protocol layer and transport                   |
| **Mist** 🌫️                                         | Optional DNS resolver for the HTTP client (`MistDNS` feature)   |
| **Common** 🧑🏻‍🏭                                       | Shared workspace types and abstractions                         |
| `bbtree`                                            | Concurrent `BBTreeMap` for active connection tracking           |
| **Compositional**, **Composite**                    | Build directives and `Element_Assembly!` declaration            |
| **Console**                                         | Shared dev-log filtering (`DevLog`) and telemetry (`Telemetry`) |
| **Lexeme**                                          | Local lexeme and template helpers                               |
| `reqwest`                                           | `HTTPS` downloads with `TLS` certificate verification           |
| `tokio`                                             | Async runtime, signals, tasks, and `Semaphore` bulkheads        |
| `notify`, `ignore`                                  | Filesystem watching and recursive directory traversal           |
| `ring`, `zeroize`, `subtle`, `sha2`, `md5`          | Cryptographic signing, secure memory, and checksums             |
| `crc32fast`, `flate2`                               | Checksum and compression helpers                                |
| `tracing`, `tracing-subscriber`, `tracing-appender` | Structured `JSON` logging with span propagation                 |
| `config`, `toml`, `dirs`                            | Configuration file loading and path discovery                   |
| `systemstat`                                        | System resource monitoring for health checks                    |

---

## Security 🔒

**Air** enforces security at multiple layers, isolating sensitive operations
from the main application process:

| Layer                     | Mechanism                                                                                                |
| ------------------------- | -------------------------------------------------------------------------------------------------------- |
| **Process Isolation**     | Separate daemon process - cryptographic and auth logic never runs in the renderer                        |
| **Network**               | Loopback-only `gRPC` on `[::1]:50053` and optional `Mist` 🌫️ DNS isolation for outbound HTTP (`MistDNS`) |
| **Credentials**           | Stored passwords encrypted with AES-256-GCM                                                              |
| **Rate Limiting**         | Token bucket rate limiting by IP or client                                                               |
| **Checksum Verification** | Downloaded artifacts verified with `SHA-256`, `SHA-512`, `MD5` or `CRC32` when checksums are provided    |
| **Audit Logging**         | Security audit subsystem with severity-classified events                                                 |
| **Singleton Enforcement** | PID locking prevents duplicate daemon instances                                                          |

> [!NOTE]
>
> `reqwest` provides outbound HTTPS, but no mTLS layer or `TlsConfig` is
> implemented in the daemon yet.

---

## Compatibility 🔌

**Air** is designed to be compatible with:

| Target          | Integration                                                                               |
| --------------- | ----------------------------------------------------------------------------------------- |
| **Mountain** ⛰️ | Communicates via `gRPC` on port 50053 - delegates updates, downloads, indexing, auth      |
| **Vine** 🌿     | Uses `Proto/Air.proto` `gRPC` contracts for all inter-process communication               |
| **Mist** 🌫️     | Optional DNS isolation for outbound HTTP requests (`MistDNS` feature + `MistDNS=Enabled`) |
| **Cocoon** 🦋   | Shares port allocation awareness - Cocoon occupies port 50052, Air occupies 50053         |
| **Common** 🧑🏻‍🏭   | Uses shared workspace types and abstractions                                              |

---

## API Reference 📖

- **[Rust API Documentation](https://rust.documentation.air.editor.land/)** 📖
- [Deep Dive](https://github.com/CodeEditorLand/Air/tree/Current/Documentation/GitHub/DeepDive.md)
    - Detailed startup sequence, `gRPC` routing, and data flow

---

## Related Documentation 📖

- [Architecture Overview](https://github.com/CodeEditorLand/Air/tree/Current/Documentation/GitHub/Architecture.md)
    - Internal module structure
- [Deep Dive](https://github.com/CodeEditorLand/Air/tree/Current/Documentation/GitHub/DeepDive.md)
    - In-depth technical details
- [Land Documentation](https://github.com/CodeEditorLand/Land/tree/Current/Documentation/GitHub/README.md) -
  Complete documentation index
- **Mountain** ⛰️ - Main application process -
  [GitHub](https://github.com/CodeEditorLand/Mountain)
- **Mist** 🌫️ - DNS isolation for the private network -
  [GitHub](https://github.com/CodeEditorLand/Mist)
- **Vine** 🌿 - `gRPC` protocol layer -
  [GitHub](https://github.com/CodeEditorLand/Vine)
- **Cocoon** 🦋 - `Node.js` vanilla `VS Code` extension host (single-process) -
  [GitHub](https://github.com/CodeEditorLand/Cocoon)
- **Grove** 🌳 - `Rust`/`WASM` extension host -
  [GitHub](https://github.com/CodeEditorLand/Grove)
- **Common** 🧑🏻‍🏭 - Shared types and abstractions -
  [GitHub](https://github.com/CodeEditorLand/Common)

---

## License ⚖️

This project is released into the public domain under the **Creative Commons CC0
Universal** license. You are free to use, modify, distribute, and build upon
this work for any purpose, without any restrictions. For the full legal text,
see the [`LICENSE`](https://github.com/CodeEditorLand/Air/tree/Current/LICENSE)
file.

---

## Changelog 📜

Stay updated with our progress! See
[`CHANGELOG.md`](https://github.com/CodeEditorLand/Air/tree/Current/CHANGELOG.md)
for a history of changes.

---

## Funding & Acknowledgements 🙏🏻

**Land** 🏞️ is proud to be an open-source endeavor. Our journey is significantly
supported by the organizations and projects that believe in the future of
open-source software.

This project is funded through
[NGI0 Commons Fund](https://NLnet.NL/commonsfund), a fund established by
[NLnet](https://NLnet.NL) with financial support from the European Commission's
[Next Generation Internet](https://ngi.eu) program. Learn more at the
[NLnet project page](https://NLnet.NL/project/Land).

<table>
	<thead>
		<tr>
			<th align="left">
				<strong>
					Land
				</strong>
			</th>
			<th align="left">
				<strong>
					PlayForm
				</strong>
			</th>
			<th align="left">
				<strong>
					NLnet
				</strong>
			</th>
			<th align="left">
				<strong>
					NGI0 Commons Fund
				</strong>
			</th>
		</tr>
	</thead>
	<tbody>
		<tr>
			<td align="left" valign="middle">
				<a href="https://editor.land">
					<img width="60" src="https://raw.githubusercontent.com/CodeEditorLand/Asset/refs/heads/Current/Logo/Land.svg" alt="Land" />
				</a>
			</td>
			<td align="left" valign="middle">
				<a href="https://PlayForm.Cloud">
					<img width="76" src="https://raw.githubusercontent.com/PlayForm/Asset/refs/heads/Current/Logo/PlayForm.svg" alt="PlayForm" />
				</a>
			</td>
			<td align="left" valign="middle">
				<a href="https://NLnet.NL">
					<img width="240" src="https://NLnet.NL/logo/banner.svg" alt="NLnet" />
				</a>
			</td>
			<td align="left" valign="middle">
				<a href="https://NLnet.NL/commonsfund">
					<img width="240" src="https://NLnet.NL/image/logos/NGI0CommonsFund_tag_black_mono.svg" alt="NGI0 Commons Fund" />
				</a>
			</td>
		</tr>
	</tbody>
</table>

---

**Project Maintainers**: Source Open
([Source/Open@editor.land](mailto:Source/Open@editor.land)) |
[GitHub Repository](https://github.com/CodeEditorLand/Air) |
[Report an Issue](https://github.com/CodeEditorLand/Air/issues) |
[Security Policy](https://github.com/CodeEditorLand/Air/security/policy)
