<table>
	<tr>
		<td>
			<a href="https://github.com/CodeEditorLand/Air" target="_blank">
				<picture>
					<source media="(prefers-color-scheme: dark)" srcset="https://img.shields.io/github/last-commit/CodeEditorLand/Air?label=Update&color=black&labelColor=black&logoColor=white&logoWidth=0" />
					<source media="(prefers-color-scheme: light)" srcset="https://img.shields.io/github/last-commit/CodeEditorLand/Air?label=Update&color=white&labelColor=white&logoColor=black&logoWidth=0" />
					<img src="https://img.shields.io/github/last-commit/CodeEditorLand/Air?label=Update&color=black&labelColor=black&logoColor=white&logoWidth=0" alt="Update" title="Update" />
				</picture>
			</a>
			<br />
			<a href="https://github.com/CodeEditorLand/Air" target="_blank">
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
			<a href="https://github.com/CodeEditorLand/Air" target="_blank">
				<picture>
					<source media="(prefers-color-scheme: dark)" srcset="https://img.shields.io/github/downloads/CodeEditorLand/Air/total?label=Download&color=black&labelColor=black&logoColor=white&logoWidth=0" />
					<source media="(prefers-color-scheme: light)" srcset="https://img.shields.io/github/downloads/CodeEditorLand/Air/total?label=Download&color=white&labelColor=white&logoColor=black&logoWidth=0" />
					<img src="https://img.shields.io/github/downloads/CodeEditorLand/Air/total?label=Download&color=black&labelColor=black&logoColor=white&logoWidth=0" alt="Download" title="Download" />
				</picture>
			</a>
		</td>
	</tr>
</table>

# [**Air**][Air] 🪁

**Plane / Owner** - Product plane, owner [`Air`][Air] 🪁: consumes
observed/classified `RouteState` rows and generated contracts; never reads
`Research/Keys`, driver crates or `Research/` artifacts; boundary audited by
`Boundary` (`MaintainBoundary` / `ElementBoundary` gates).

The Native Background Daemon for [`Land`][Land] 🏞️

> **`VS Code` cold-starts slowly because everything initializes fresh each
> launch. Updates require a full restart that kills open terminals and
> in-progress work. There is no mechanism to pre-stage work between sessions.**

_"The next version is already downloaded and verified before you decide to
update. The main window never blocks waiting for a download."_

[![License: CC0-1.0](https://img.shields.io/badge/License-CC0_1.0-lightgrey.svg)](https://github.com/CodeEditorLand/Air/tree/Current/LICENSE)
[<img src="https://editor.land/Image/Rust.svg" width="14" alt="Rust" />](https://www.rust-lang.org/)
[![Crates.io](https://img.shields.io/crates/v/Air.svg)](https://crates.io/crates/Air)
[<img src="https://editor.land/Image/Rust.svg" width="14" alt="Rust" />](https://www.rust-lang.org/)
[![Rust Version](https://img.shields.io/badge/Rust-1.85.0+-orange.svg)](https://www.rust-lang.org/)
[![Edition](https://img.shields.io/badge/Edition-2024-blue.svg)](https://doc.rust-lang.org/edition-guide/rust-2024/index.html)

**[Rust API Documentation](https://rust.documentation.air.editor.land/)** 📖

---

## Table of Contents 📑

1. [Overview](#overview)
2. [Key Features](#key-features)
3. [Core Architecture Principles](#core-architecture-principles)
4. [System Architecture](#system-architecture)
5. [Key Components](#key-components)
6. [Project Structure](#project-structure)
7. [In the Land Project](#in-the-land-project)
8. [Getting Started](#getting-started)
9. [Security](#security)
10. [Compatibility](#compatibility)
11. [API Reference](#api-reference)
12. [Related Documentation](#related-documentation)
13. [License](#license)
14. [Changelog](#changelog)
15. [Funding & Acknowledgements](#funding--acknowledgements)

---

## Overview 📋

[**Air**][Air] 🪁 is the lightweight, persistent daemon that powers the
background capabilities of the [**Land**][Land] 🏞️ Code Editor. While
[**Mountain**][Mountain] ⛰️ handles the core application logic and UI,
[**Air**][Air] 🪁 runs beside it as a `Rust` sidecar process. It keeps the main
editor responsive by offloading updates, large downloads, session signing and
file indexing.

[**Air**][Air] 🪁 is one of the 17 Land Elements and a background service, not
the editor shell: [`Rest`][Rest] ⛱️ owns the compiled VS Code tree,
[`Mountain`][Mountain] ⛰️ is the Tauri backend, [`Cocoon`][Cocoon] 🦋 hosts the
extension host and [`Cache`][Cache] 📦 provides process-wide caching inside
[`Mountain`][Mountain] ⛰️.

[**Mountain**][Mountain] ⛰️'s `AirStart` spawns [**Air**][Air] 🪁 when the
`AirIntegration` feature is compiled and `Spawn` is not `0` or `false`, then
connects through [**Vine**][Vine] 🌿 as `air-main` on `[::1]:50053` by default.
[**Air**][Air] 🪁 serves the 17-RPC `AirService` and has no
[`Mountain`][Mountain] ⛰️ `gRPC` client; its own `Configuration/Source/Client/`
module is for CLI commands, scripts and tests.

`VS Code` cold-starts slowly because everything initializes fresh each launch.
Updates require a full restart. [**Air**][Air] 🪁 runs as a persistent
background process that survives window closures. It pre-stages updates and
keeps a persistent file index across sessions, so the editor is ready the moment
you launch it.

**[`Air`][Air] 🪁 is engineered to:**

1. **Serve as the Persistent Background Daemon** - Run as a standalone process
   alongside [**Mountain**][Mountain] ⛰️ and serve `AirService` over
   [**Vine**][Vine] 🌿 `gRPC`. It survives window closures and keeps background
   services alive across sessions.
2. **Own the Update Lifecycle** - Download, verify and apply updates for
   [**Land**][Land] 🏞️ without interrupting the user. Updates are staged for the
   next start, with rollback when an install fails.
3. **Offload Heavy Network Operations** - Manage large downloads for extensions,
   language servers and dependencies. Transfers resume after interruption and
   report progress as they run.
4. **Isolate Security-Critical Operations** - Keep session-token signing, secure
   credential storage and authentication token handling inside the daemon.
   Sensitive logic never runs in the main application process.

**Updates arrive before you ask.** [**Air**][Air] 🪁 checks the release
channels, downloads and verifies the next version, and stages it. The main
window never blocks waiting for a download.

**Heavy work stays off the main window.** Large downloads resume after a pause
or a dropped connection. The workspace index persists between sessions, so
search is ready when the editor opens.

**Sign-in and credentials stay in the daemon.** [**Air**][Air] 🪁 owns
authentication sessions, signing keys and stored credentials. The editor asks
for a sign-in and receives a token.

---

## Key Features 🪁

- **`gRPC` Native Communication.**

    All communication with [**Mountain**][Mountain] ⛰️ travels over a
    [**Vine**][Vine] 🌿 `gRPC` channel on `[::1]:50053`. The protocol is
    strongly typed with `protobuf` contracts; the server uses a session token
    (`VINE_AUTH_TOKEN`), route-policy assertion and optional TLS, and
    `DownloadStream` streams download chunks. [**Air**][Air] 🪁 serves
    `AirService` and does not call [**Mountain**][Mountain] ⛰️ over `gRPC`.

- **Self-Contained Daemon Lifecycle.**

    [**Air**][Air] 🪁 runs as an independent process with a PID-file singleton
    check and one `Tokio` runtime. It shuts down gracefully on
    `SIGINT`/`SIGTERM` or a `Restart` request, survives window closures and can
    generate systemd, launchd and Windows service files.

- **Resilient Update Engine.**

    [**Air**][Air] 🪁 checks the `Stable`, `Insiders` and `Preview` channels,
    downloads updates in resumable chunks and verifies checksums, the optional
    Ed25519 manifest signature and the platform code signature through
    `Common::Domain::PlatformSignature`. `LAND_UPDATE_PUBLIC_KEY` holds the
    base64 public key shared with `Common::Domain::UpdateSignature`: a manifest
    signature is verified on download, apply and `VerifyUpdate`, and a signed
    package fails closed when the key is unset and refuses an invalid base64 key
    or signature. `DownloadUpdate` writes the manifest signature to
    `<package>.sig`; apply and `VerifyUpdate` always verify the platform code
    signature (Windows Authenticode, macOS Gatekeeper/pkgutil, or on Linux a
    detached `.asc`/`.sig`, failing closed when neither exists).
    `CheckForUpdates` updates `UpdateStatus` and logs but emits no push event
    (callers read the RPC reply or `GetStatus`). `RollbackHistory` keeps at most
    five versions, and a staged install rolls back when the platform install
    fails.

- **Isolated Security Boundaries.**

    Session-token signing, authentication and credential storage run inside the
    daemon. The authentication service encrypts stored passwords with
    AES-256-GCM; signing and encryption keys are generated in memory and not
    persisted. `Configuration/Source/Security/` adds rate limiting, checksum
    verification and an audit log.

- **Workspace File Indexing.**

    The daemon keeps a persistent index of files and symbols. Symbol extraction
    covers `Rust` and `TypeScript`, and search supports `Literal`, `Regex`,
    `Fuzzy` and `Exact` modes. The index is persisted as `file_index.json` under
    the configured index directory and populated on demand through `IndexFiles`;
    the watcher, debounce processor and periodic re-index tasks under
    `Configuration/Source/Indexing/Background/` start when `StartAll` is called.

- **Observability and Diagnostics.**

    Structured `JSON` logs carry trace IDs, with rotation and sensitive-data
    filtering. `DevLog` provides tag-filtered development logging gated by
    `Trace`, and OTLP span emission is compiled out of release builds; shared
    telemetry is OTLP-only and opt-in in development builds, and no analytics
    endpoint is called. `Configuration/Source/Metrics/` collects process-wide
    counters and renders Prometheus text, but no HTTP `/metrics` endpoint is
    started. Health checks use `HealthCheckConfig` thresholds (30 s interval,
    100 history records, 3 consecutive failures, 5000 ms response threshold,
    auto recovery on, 60 s recovery timeout), four degradation levels and
    resource warnings.

- **CLI, Configuration and Resource Limits.**

    The [`Air`][Air] 🪁 binary exposes `Start`, `Status`, `Restart`, `Config`,
    `Metrics`, `Logs` and `Debug` verbs, with `Config`/`Debug` operations and
    JSON output where supported. `Start` honors `--Bind` first, then the
    configured `gRPC.BindAddress`, then `[::1]:50053`; the daemon writes a state
    file (`<config_dir>/Air/daemon-state.json`) so CLI commands find a daemon
    started with custom flags. `Restart` with no service asks the daemon to shut
    down and relaunch the same executable with the same arguments; a named
    service restarts in place for `authentication`, `updates`, `downloader` or
    `indexing`, and an unknown name is refused.
    `Configuration/Source/Configuration/` loads TOML with schema validation,
    eleven `AIR_*` environment overrides, backups in `.ConfigBackups`, rollback
    and hot reload: the daemon watches the configuration file, swaps the live
    configuration in `ApplicationState`, applies `Logging.ConsoleEnabled`
    immediately and requests a restart when `gRPC.BindAddress` changes; log
    file, level and rotation changes require a restart. Services that re-read
    the live configuration pick up changes (downloader cache/HTTP timeout,
    updater channel/interval, authentication credentials path).
    `ApplicationState` tracks `ResourceUsage` and stored resource limits;
    `SetResourceLimits` keeps an omitted cap unchanged, `CheckResourceLimits`
    compares the caps with the last sampled usage when asked, and
    `RegisterConnection` refuses more than 10 [`Mountain`][Mountain] ⛰️
    connections per client; no background sampler enforces the caps.

- **Plugin Runtime Limits.**

    A plugin is a directory with a `plugin.json` manifest. Native executable
    entries (a Windows `.exe` or a Unix file with an execute bit) run as child
    processes; JavaScript/TypeScript (`.js`/`.mjs`/`.cjs`/`.ts`/`.mts`/`.cts`),
    `.wasm`, batch and other non-executable entries are manifest-only and their
    lifecycle hooks refuse explicitly, because [`Air`][Air] 🪁 has no script or
    WASM plugin runtime. A spawned plugin is not OS-sandboxed
    (`PluginSandboxConfig` is advisory), permissions are not enforced, crash
    detection is pull-based on `GetState`/`OnLoad`/`OnStart`, and inter-plugin
    messages are refused by the trait default.

- **Resilience Everywhere.**

    The shared `Configuration/Source/Resilience/` module wraps outbound calls in
    retry with exponential backoff and jitter, circuit breakers, bulkhead
    isolation, cascading deadlines and an orchestrator; the downloader and
    update manager use retry and circuit breaking.

---

## Core Architecture Principles 🏗️

| Principle                      | Description                                                                                                                                              | Key Components                                                                                                                                |
| ------------------------------ | -------------------------------------------------------------------------------------------------------------------------------------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------- |
| **Sidecar Isolation**          | Run as a standalone daemon process, surviving independently of the main window lifecycle for persistent background operations.                           | `Configuration/Source/Daemon/`, `Configuration/Source/Binary.rs`, PID lock                                                                    |
| **`gRPC` IPC Boundary**        | Use [**Vine**][Vine] 🌿 (`tonic`-based `gRPC`) for all communication with [**Mountain**][Mountain] ⛰️, ensuring a high-performance and well-defined API. | `Configuration/Source/Vine/`, `Proto/Air.proto`, `OUT_DIR/air.rs` bindings                                                                    |
| **Service Modularity**         | Each capability (updates, downloads, auth, indexing) lives in its own module with independent startup and health monitoring.                             | `Configuration/Source/Updates/`, `Configuration/Source/Downloader/`, `Configuration/Source/Authentication/`, `Configuration/Source/Indexing/` |
| **Resilience by Default**      | Wrap outbound calls in retry-with-backoff, circuit breakers, bulkheads, and timeouts via the `Configuration/Source/Resilience/` module.                  | `Configuration/Source/Resilience/`, `Configuration/Source/HealthCheck/`                                                                       |
| **Secure Credential Handling** | Keep raw secrets out of the main process; store credentials with AES-256-GCM (`ring`), keep keys in memory, and audit access.                            | `Configuration/Source/Security/`, `Configuration/Source/Authentication/`                                                                      |

---

## System Architecture 🏗️

```mermaid
graph LR
    classDef mountain fill:#f0d0ff,stroke:#9b59b6,stroke-width:2px,color:#2c0050;
    classDef air      fill:#e0f4ff,stroke:#2471a3,stroke-width:2px,color:#001040;
    classDef external fill:#ebebeb,stroke:#888,stroke-width:1px,stroke-dasharray:5 5,color:#333;
    classDef infra    fill:#fff3c0,stroke:#f39c12,stroke-width:1px,stroke-dasharray:5 5,color:#5a3e00;

    subgraph MOUNTAIN["Mountain ⛰️ - Main Application"]
        MountainIPC["AirStart spawns Air and connects as air-main"]:::mountain
    end

    subgraph AIR["Air 🪁 - Persistent Background Daemon ([::1]:50053)"]
        direction TB
        subgraph COMM["Configuration/Source/Vine/ - gRPC Transport"]
            VineServer["Server/ - gRPC service (Generated.rs includes OUT_DIR/air.rs)"]:::air
        end
        subgraph CORE["Configuration/Source/ - Core Services"]
            Updates["Updates/ - version check, download, verify, staged install, rollback"]:::air
            Downloader["Downloader/ - parallel chunks, rate-limit, resume, retry"]:::air
            Auth["Authentication/ - token mgmt, AES-256-GCM, session signing"]:::air
            Indexing["Indexing/ - file index, symbol extract, FS watch, search"]:::air
        end
        subgraph INFRA["Configuration/Source/ - Infrastructure"]
            Health["HealthCheck/ - Alive/Responsive/Functional, auto-recovery"]:::infra
            Resilience["Resilience/ - retry backoff, circuit breaker, bulkhead"]:::infra
            Metrics["Metrics/ - Prometheus text export, latency, success rate"]:::infra
            Security["Security/ - checksums, rate limits, secure storage, audit"]:::infra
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

| Path                                                       | Protocol                                                          | Use Case                                    |
| ---------------------------------------------------------- | ----------------------------------------------------------------- | ------------------------------------------- |
| [**Mountain**][Mountain] ⛰️ → [**Air**][Air] 🪁 via `gRPC` | `protobuf` over `gRPC` on port 50053                              | Delegate updates, downloads, indexing, auth |
| [**Air**][Air] 🪁 → External via `HTTP`                    | `HTTPS` with optional [`Mist`][Mist] 🌫️ DNS isolation (`MistDNS`) | Update servers, extension registries        |

---

## Key Components 🧩

| Component          | Path                                     | Description                                                                                                                                                                                                      |
| ------------------ | ---------------------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Binary Entry Point | `Configuration/Source/Binary.rs`         | Entry point: runs `RunDaemon` on the `Tokio` runtime and shuts the logger down                                                                                                                                   |
| Library Root       | `Configuration/Source/Library.rs`        | Module tree, constants (`Version`, `DefaultBindAddress`, `DefaultConfigFile`, `ProtocolVersion`), `AirError`, `Result`, `Utility`                                                                                |
| Element Assembly   | `Configuration/Source/Assembly.rs`       | `Compositional::Element_Assembly!` declaration: 8 materials, requires `clock`/`socket`, provides `daemon`                                                                                                        |
| Boundary Gate      | `Configuration/Source/Boundary.rs`       | Product-plane boundary gate delegated to `Common::Boundary`; `Test/Boundary.rs` runs the shared tests and two focused checks                                                                                     |
| Development Log    | `Configuration/Source/DevLog.rs`         | `dev_log!`/`otel_span!` macros over `Console::DevLog` and `Console::Telemetry`                                                                                                                                   |
| Template           | `Source/Template.rs`                     | Element index card rendered with Topcoat's `view!`                                                                                                                                                               |
| Daemon Lifecycle   | `Configuration/Source/Daemon/`           | PID-file lock, status, exit codes, platform service files and install helpers                                                                                                                                    |
| CLI Interface      | `Configuration/Source/CLI/`              | `Start`, `Status`, `Restart`, `Config`, `Metrics`, `Logs` and `Debug` verbs; dispatch and output formatting                                                                                                      |
| `gRPC` Client      | `Configuration/Source/Client/`           | [`Air`][Air] 🪁's own `AirClient` and `AirServiceProvider` for CLI commands, scripts and tests; [`Air`][Air] does not call [`Mountain`][Mountain] ⛰️                                                                 |
| `gRPC` Protocol    | `Configuration/Source/Vine/`             | `Configuration/Source/Vine/Generated.rs` includes `OUT_DIR/air.rs`; `Configuration/Source/Vine/Server/` implements the 17 `AirService` RPCs; `Configuration/Source/Vine/Error/` holds compatibility constructors |
| Application State  | `Configuration/Source/ApplicationState/` | Shared daemon state: configuration, service statuses, connections, requests, metrics, resources and restart requests                                                                                             |
| Configuration      | `Configuration/Source/Configuration/`    | `TOML` loading with schema validation, eleven `AIR_*` environment overrides, backups and hot reload                                                                                                              |
| Updates            | `Configuration/Source/Updates/`          | Version checking, download, verification, platform package install, rollback history and checksums                                                                                                               |
| Downloader         | `Configuration/Source/Downloader/`       | Parallel downloads, chunk transfers, rate limiting, resume capability                                                                                                                                            |
| Authentication     | `Configuration/Source/Authentication/`   | Token management, credential storage and AES-256-GCM encryption                                                                                                                                                  |
| Indexing Engine    | `Configuration/Source/Indexing/`         | File index, symbol extraction, scanning, persistent storage, FS watch and search                                                                                                                                 |
| Health Check       | `Configuration/Source/HealthCheck/`      | Multi-level health monitoring (alive, responsive, functional) with auto-recovery                                                                                                                                 |
| Logging            | `Configuration/Source/Logging/`          | Structured `JSON` logging with trace-ID propagation, rotation, sensitive data filtering                                                                                                                          |
| Metrics            | `Configuration/Source/Metrics/`          | Process-wide counters and Prometheus text export                                                                                                                                                                 |
| Resilience         | `Configuration/Source/Resilience/`       | Retry with exponential backoff, circuit breaker, bulkhead, timeout management                                                                                                                                    |
| Security           | `Configuration/Source/Security/`         | Checksum verification, rate limiting, secure storage, secure bytes and audit subsystem                                                                                                                           |
| Tracing            | `Configuration/Source/Tracing/`          | In-memory span store, sampling, span events and context propagation                                                                                                                                              |
| HTTP Client        | `Configuration/Source/HTTP.rs`           | Secured HTTP client; custom DNS via [`Mist`][Mist] 🌫️ only with the `MistDNS` feature and `Mist::Function::Enabled::Fn()` (`MistDNS=Enabled`), `TLS`, timeout management                                         |
| Plugin System      | `Configuration/Source/Plugins/`          | Plugin contract, model and runtime: discovery, loading, advisory sandbox metadata, event bus and capability metadata                                                                                             |

### Startup, Arguments and Signals ⚙️

Startup, argument parsing, config loading, logging initialization and signal
handling live in `Configuration/Source/Binary.rs`, `Configuration/Source/CLI/`
and `Configuration/Source/Binary/Support/`. `RunDaemon` in
`Configuration/Source/Binary/Support/Daemon/RunDaemon.rs` owns the boot order.

| Unit                                                                         | Entry point                                | Responsibility                                                                                                                                                        |
| ---------------------------------------------------------------------------- | ------------------------------------------ | --------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `Configuration/Source/CLI/`                                                  | `Root::CLIRootRow::parse` / `CLI::Run::Fn` | Parses the PascalCase verb surface and maps it to daemon options or a CLI command                                                                                     |
| `Configuration/Source/Binary/Support/Daemon/RunDaemon.rs`                    | `RunDaemon::Fn`                            | Initializes telemetry, arguments, environment, config, logging, PID lock, state, hot reload, services, health checks, [`Vine`][Vine] 🌿 bind, monitors and shutdown     |
| `Configuration/Source/Binary/Support/Logging/InitializeLoggingWithConfig.rs` | `InitializeLoggingWithConfig`              | Installs the structured logger from `AIR_LOG_JSON`/`AIR_LOG_FILE`/`AIR_LOG_DIR`, `RUST_LOG`, and the configured `Logging.FilePath`/`Level`/rotation settings          |
| `Configuration/Source/Binary/Support/Daemon/WaitForShutdownSignal.rs`        | `WaitForShutdownSignal`                    | Awaits `SIGINT`/`SIGTERM`; `RunDaemon` then drains in-flight work, stops services and releases the daemon lock                                                        |
| `Configuration/Source/Binary/Support/Address/ResolveBindAddress.rs`          | `ResolveBindAddress`                       | Uses `--Bind`, then configured `gRPC.BindAddress`, then `DefaultBindAddress` (`[::1]:50053`); `RunDaemon` logs [**Cocoon**][Cocoon] 🦋's port (`50052`) for reference |
| `Configuration/Source/Binary/Support/State/WriteDaemonState.rs`              | `WriteDaemonState`                         | Publishes the bind address and config path for CLI invocations                                                                                                        |

> [!NOTE]
>
> The daemon binds the configured `gRPC.BindAddress` (default `[::1]:50053`)
> unless `--Bind` overrides it; port `50052` belongs to [**Cocoon**][Cocoon] 🦋
> and is only logged for reference. The [**Vine**][Vine] 🌿 server enforces
> route policy, a session token (`VINE_AUTH_TOKEN`) and optional TLS.

### Development Logging 🔍

[`Configuration/Source/DevLog.rs`](https://github.com/CodeEditorLand/Air/tree/Current/Configuration/Source/DevLog.rs)
is a tag-filtered development logger driven by the `Trace` environment variable.
It is silent by default - an unset `Trace` produces no output at all, which is
what keeps a background daemon quiet. The same tag vocabulary works across
[**Mountain**][Mountain] ⛰️, [**Air**][Air] 🪁, [**Wind**][Wind] 🍃 and
[**Sky**][Sky] 🌌, and `Trace=short` additionally aliases long app-data paths to
`$APP` and collapses consecutive duplicates with an `(x14)` suffix.

The macros delegate to the shared **Console** crate: `dev_log!` checks
`Console::DevLog::Filter::IsEnabled::Fn(Tag)` before calling
`Console::DevLog::Write::Fn::Fn(Tag, ...)`, and `NowNano()` calls
`Console::Telemetry::Emit::Timestamp::Fn()`. `EmitOTLPSpan` calls
`Console::Telemetry::Emit::Traces::Span_Gated::Fn(...)` but returns immediately
outside debug builds, so OTLP span export is debug-only.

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
`OUT_DIR`, producing both the client and server halves of `AirService` - the 17
RPCs covering authentication, updates, downloads, indexing, monitoring,
resources, configuration and lifecycle.

`Configuration/Source/Vine/Generated.rs` includes the generated file:

```rust
pub mod air {
    include!(concat!(env!("OUT_DIR"), "/air.rs"));
}
```

> [!WARNING]
>
> There is no checked-in generated source tree and no hand-written binding -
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
│       ├── Binary/Support/               # Boot: Address, CLI, Daemon, Log, Logging, MetricsExport, State
│       ├── Assembly.rs                   # Compositional::Element_Assembly! declaration
│       ├── Boundary.rs                   # Product-plane boundary gate
│       ├── Template.rs                   # Local C lexeme
│       ├── DevLog.rs                     # dev_log! / otel_span! over Console
│       ├── HTTP.rs                       # Secured HTTP clients and optional Mist DNS
│       ├── ApplicationState/             # Shared daemon state
│       ├── Authentication/               # Sessions, credentials, signing and encryption keys
│       ├── CLI/                          # Verbs, dispatch and output formatting
│       ├── Client/                       # AirClient and AirServiceProvider
│       ├── Configuration/                # TOML, schema, env overrides, backups, hot reload
│       ├── Daemon/                       # PID lock, status, platform service files
│       ├── Downloader/                   # Queue, chunks, retries, rate limit
│       ├── HealthCheck/                  # Probes, history, degradation, recovery
│       ├── Indexing/                     # Scan, symbols, state, store, watch, background
│       ├── Logging/                      # Context logger, rotation, sensitive-data filter
│       ├── Metrics/                      # Counters and Prometheus text export
│       ├── Plugins/                      # Contract, Model, Runtime
│       ├── Resilience/                   # Retry, circuit breaker, bulkhead, timeout
│       ├── Security/                     # Checksums, rate limits, secure storage, audit
│       ├── Tracing/                      # In-memory span store, sampling, propagation
│       ├── Updates/                      # Check, download, verify, install, rollback
│       └── Vine/                         # Generated.rs, Server/, Error/
├── Proto/
│   └── Air.proto                         # 17 RPCs of AirService
├── Source/
│   └── Template.rs                       # Element index card source
├── Test/
│   ├── Assembly.rs                       # Compositional::Element_Assembly_Test!
│   ├── Boundary.rs                       # Common::Boundary_Tests!(Air)
│   └── Boundary/                         # UpdateSignatureFailsClosed.rs, PanicPathsStayContained.rs
└── Documentation/
    ├── GitHub/
    │   ├── README.md
    │   ├── Architecture.md
    │   └── DeepDive.md
    └── Rust/
        ├── README.md
        └── doc/                          # Cargo doc output
```

---

## In the Land Project 🔌

[**Air**][Air] 🪁 is the persistent background daemon for the Land ecosystem. It
serves `AirService` for [**Mountain**][Mountain] ⛰️ over [**Vine**][Vine] 🌿
(`gRPC`) on port `[::1]:50053` and uses [**Mist**][Mist] 🌫️ for DNS isolation on
its HTTP client when the `MistDNS` feature is compiled and `MistDNS=Enabled`
(otherwise plain system DNS).

| Role                | Details                                                                                                  |
| ------------------- | -------------------------------------------------------------------------------------------------------- |
| **Daemon Process**  | Persistent executable that runs independently of the main window, even after the window closes           |
| **Server Host**     | Hosts a local `gRPC` server on `[::1]:50053` to accept commands from [**Mountain**][Mountain] ⛰️         |
| **Update Delegate** | Owns update verification, staging, platform package installation and rollback for the parent application |
| **Session Signer**  | Generates an Ed25519 signing key and signs URL-safe session tokens; stores credentials                   |
| **Traffic Manager** | Proxy/downloader that keeps large network operations off the main renderer process                       |
| **File Indexer**    | Maintains a persistent file index with symbol extraction and fast search across the workspace            |
| **Health Monitor**  | Periodically checks all service health with automatic recovery and degradation tracking                  |

### Integration 🔗

| Consumer                    | How [`Air`][Air] 🪁 Is Used                                                                                                                                                                                                                          |
| --------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| [**Mountain**][Mountain] ⛰️ | Spawns the daemon from `AirStart` when `AirIntegration` is compiled and `Spawn` is not `0` or `false`, connects through [**Vine**][Vine] 🌿 as `air-main`, and calls the 17 `AirService` RPCs over the configured address (default `[::1]:50053`). |
| [**Vine**][Vine] 🌿         | Supplies the `tonic` `gRPC` layer, route policy, session token, interceptor and optional TLS; `Proto/Air.proto` is this repository's own contract.                                                                                                 |
| [**Mist**][Mist] 🌫️         | Provides the optional DNS resolver for `Configuration/Source/HTTP.rs` (`MistDNS` feature + `MistDNS=Enabled`).                                                                                                                                     |
| [**Cocoon**][Cocoon] 🦋     | Neighbouring `gRPC` service on port `50052`; [`Air`][Air] 🪁 logs that port at startup for reference.                                                                                                                                                |
| [**Common**][Common] 🧑🏻‍🏭     | Shared telemetry (`Common::Telemetry`), boundary rules (`Common::Boundary`) and workspace types.                                                                                                                                                   |
| **Console**                 | Shared dev-log filter (`Console::DevLog`) and telemetry exporter (`Console::Telemetry`).                                                                                                                                                           |
| **Compositional**           | Build directives (`Configuration/Build.rs`) and `Compositional::Element_Assembly!` in `Assembly.rs`.                                                                                                                                               |

> [!NOTE]
>
> [`Air`][Air] 🪁's `Configuration/Source/Client/` is its own client surface for
> CLI commands, scripts and tests; [`Air`][Air] 🪁 does not call
> [**Mountain**][Mountain] ⛰️ over `gRPC`.

### Port Allocation 🌐

| Process                 | Port    | Protocol                                         | Purpose                                        |
| ----------------------- | ------- | ------------------------------------------------ | ---------------------------------------------- |
| [**Air**][Air] 🪁       | `50053` | [**Vine**][Vine] 🌿 / `Proto/Air.proto` (`gRPC`) | Daemon services - updates, downloads, indexing |
| [**Cocoon**][Cocoon] 🦋 | `50052` | [**Vine**][Vine] 🌿 `gRPC` (extension host)      | VS Code extension hosting                      |

`Proto/Air.proto` is this repository's own contract and generates the daemon's
service surface. [`Cocoon`][Cocoon] 🦋's port `50052` belongs to the
[**Vine**][Vine] 🌿 protocol layer; its contract lives in the
[**Vine**][Vine] 🌿 repository.

[`Air`][Air] 🪁 is part of the networking/IPC connectivity stack alongside
[**Mist**][Mist] 🌫️ (DNS isolation) and [**Vine**][Vine] 🌿 (`gRPC` protocol
layer).

### Elements [`Air`][Air] 🪁 Does Not Talk To 🚫

Several Elements sit outside the daemon's runtime path. [**Air**][Air] 🪁
neither imports them nor opens a socket to them, and they are listed here so the
boundary is explicit rather than merely unmentioned:

| Element                     | Responsibility                                                                      | Relationship to [**Air**][Air] 🪁                                                     |
| --------------------------- | ----------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------- |
| [**Cache**][Cache] 📦       | Process-wide caching primitives (`AssetMemoryMap`, `PathCanon`)                     | Runs inside [**Mountain**][Mountain] ⛰️, not the daemon                               |
| [**Maintain**][Maintain] 💪🏻 | Maintenance toolkit: builds, runs, dependency policy, format and boundary gates     | Build-time only - never linked into the daemon binary                                 |
| [**Rest**][Rest] ⛱️         | `TypeScript` compiler and output-transform engine; owns the compiled `VS Code` tree | Build-time only - no runtime surface                                                  |
| [**Sky**][Sky] 🌌           | `Astro`-based UI component layer                                                    | Renders in the window; reaches [**Air**][Air] 🪁 only via [**Mountain**][Mountain] ⛰️ |
| [**Wind**][Wind] 🍃         | Renderer-side `Electron` → `Tauri` compatibility layer                              | Peer layer on the `TypeScript` side                                                   |
| [**Worker**][Worker] 🍩     | Service worker - asset caching, offline support, dynamic `CSS`                      | Browser-context worker, unrelated to the native daemon                                |

> [!NOTE]
>
> This table is a boundary statement: everything above is deliberately absent
> from the daemon's dependency graph in `Cargo.toml`.

Typical usage flow:

1. **Spawn:** [**Mountain**][Mountain] ⛰️'s `AirStart` spawns [**Air**][Air] 🪁
   when `AirIntegration` is compiled and `Spawn` is not `0` or `false`, and
   passes the bind address, gRPC address, log directory and `VINE_AUTH_TOKEN`.
   [`Mountain`][Mountain] ⛰️ does not probe for an existing daemon; the PID-file
   check refuses a second instance.
2. **Connect:** [**Mountain**][Mountain] ⛰️ connects through [**Vine**][Vine] 🌿
   as `air-main` to [**Air**][Air] 🪁's local port `[::1]:50053`.
3. **Delegate:** When a user requests an update or large download,
   [**Mountain**][Mountain] ⛰️ sends a command to [**Air**][Air] 🪁 and
   immediately returns control to the user.
4. **Monitor:** [**Air**][Air] 🪁 streams download chunks over `DownloadStream`
   and reports status through `GetStatus`; [**Mountain**][Mountain] ⛰️ updates
   the UI from those replies.

> [!NOTE]
>
> [**Mountain**][Mountain] ⛰️ degrades gracefully when [**Air**][Air] 🪁 is
> unavailable: `AirStart` returns `Ok(())` on every failure path and the
> workbench continues without update, index or system-monitor capability.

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

Land builds each Element as a single Variant through
`Maintain Build --Variant <name>`, or one named profile through
`Maintain Build --Profile <name>`. The direct Cargo commands above remain
available for a standalone build.

### Test 🧪

```bash
# Run the Air assembly declaration test
cargo test -p Air --test Assembly

# Run the boundary gate tests
cargo test -p Air --test Boundary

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

# Restart the daemon, or one named service in place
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

All verbs are wired: `Status`, `Metrics`, `Config Get`/`Set`/`Reload`/`Show` and
`Debug HealthCheck` call the daemon over `gRPC`, while `Logs` reads the
configured log file and `Config Validate`, `Debug DumpState`,
`Debug DumpConnections` and `Debug Diagnostics` run locally. CLI commands
connect to `AIR_DAEMON_ADDRESS`, then the running daemon's state file, then the
configured `gRPC.BindAddress` (with the recorded `--Config` path), then
`[::1]:50053`. `Restart` calls the `Restart` RPC: an empty service asks the
daemon to shut down and relaunch the same executable with the same arguments; a
named service restarts in place for `authentication`, `updates`, `downloader` or
`indexing`, and an unknown name is refused.

### As a Library 📦

```rust
use LibraryAir::Configuration::ConfigurationManager::Struct as ConfigurationManager;
use LibraryAir::{DefaultBindAddress, Version};

// Load the daemon configuration through the shared manager
let Manager = ConfigurationManager::New(None)?;
let Config = Manager.LoadConfiguration().await?;

println!("Air {} configured; bind {}", Version, DefaultBindAddress);
```

```rust
use LibraryAir::dev_log;

// Tag-filtered development logging controlled by the Trace variable
dev_log!("lifecycle", "Air daemon starting");
```

### Available Features ⚙️

| Feature    | Description                                                                                                                                     |
| ---------- | ----------------------------------------------------------------------------------------------------------------------------------------------- |
| `default`  | Empty; no optional subsystem is compiled in by default                                                                                          |
| `appimage` | Gates Linux `AppImage` package handling in `Configuration/Source/Updates/Manager/UpdateManager/Methods/Verify2/ApplyLinuxAppImageUpdate.rs`     |
| `deb`      | Gates Linux `Debian` package handling in `Configuration/Source/Updates/Manager/UpdateManager/Methods/Verify2/ApplyLinuxDebUpdate.rs`            |
| `rpm`      | Gates Linux `RPM` package handling in `Configuration/Source/Updates/Manager/UpdateManager/Methods/Verify2/ApplyLinuxRpmUpdate.rs`               |
| `MistDNS`  | Compiles [`Mist`][Mist] 🌫️'s `DNS` feature and attaches `Mist::Resolver::Loopback` when `Mist::Function::Enabled::Fn()` holds (`MistDNS=Enabled`) |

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

| Crate / Package                                     | Purpose                                                                                          |
| --------------------------------------------------- | ------------------------------------------------------------------------------------------------ |
| `tonic`, `prost`, `tonic-prost`                     | `gRPC` server/client and Protocol Buffer code generation                                         |
| `tonic-prost-build`                                 | Build-script `gRPC` and Protocol Buffer code generation                                          |
| [**Vine**][Vine] 🌿                                 | Workspace `gRPC` protocol layer and transport                                                    |
| [**Mist**][Mist] 🌫️                                 | Optional DNS resolver for the HTTP client (`MistDNS` feature)                                    |
| [**Common**][Common] 🧑🏻‍🏭                             | Shared telemetry, boundary rules and workspace types                                             |
| `bbtree`                                            | Concurrent `BBTreeMap` for active connection tracking                                            |
| **Compositional**, **Composite**                    | Build directives and `Element_Assembly!` declaration                                             |
| **Console**                                         | Shared dev-log filtering (`DevLog`) and telemetry (`Telemetry`)                                  |
| **Lexeme**                                          | Local lexeme and template helpers                                                                |
| `reqwest`                                           | `HTTPS` downloads with `TLS` certificate verification                                            |
| `tokio`                                             | Async runtime, signals, tasks, and `Semaphore` bulkheads                                         |
| `notify`, `ignore`                                  | Filesystem watching and recursive directory traversal                                            |
| `ring`, `zeroize`, `subtle`, `md5`                  | Cryptographic signing, secure memory, SHA-256 checksums and legacy update-feed MD5 compatibility |
| `crc32fast`, `flate2`                               | Checksum and compression helpers                                                                 |
| `tracing`, `tracing-subscriber`, `tracing-appender` | Structured `JSON` logging with span propagation                                                  |
| `toml`, `dirs`                                      | Configuration file loading and path discovery                                                    |
| `systemstat`                                        | System resource monitoring for health checks                                                     |

---

## Security 🔒

[**Air**][Air] 🪁 enforces security at multiple layers, isolating sensitive
operations from the main application process:

| Layer                     | Mechanism                                                                                                                                                                                                  |
| ------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| **Process Isolation**     | Separate daemon process - session signing, cryptographic and auth logic never runs in the renderer                                                                                                         |
| **Network**               | Loopback-only `gRPC` on `[::1]:50053` by default with a session token (`VINE_AUTH_TOKEN`), route-policy assertion and optional TLS; optional [`Mist`][Mist] 🌫️ DNS isolation for outbound HTTP (`MistDNS`) |
| **Credentials**           | Stored passwords encrypted with AES-256-GCM; signing and encryption keys are generated in memory and not persisted                                                                                         |
| **Rate Limiting**         | Token bucket rate limiting by IP or client                                                                                                                                                                 |
| **Checksum Verification** | Downloaded artifacts verified with the primary `SHA-256` checksum, optional upstream-feed `SHA-512`/`CRC32`/`MD5` additional checksums, Ed25519 signature (fail-closed) and platform code signature        |
| **Audit Logging**         | Security audit subsystem with severity-classified events                                                                                                                                                   |
| **Singleton Enforcement** | PID-file check prevents a second daemon when the PID file names a live [`Air`][Air] 🪁 process; it is not an OS-level lock                                                                                   |

> [!NOTE]
>
> Outbound HTTPS uses `reqwest` with TLS certificate verification. The
> [**Vine**][Vine] 🌿 server's optional TLS is configured through
> `Vine::Security::TLS::ServerTLSFromEnv` (`MOUNTAIN_ENABLE_TLS`,
> `MOUNTAIN_TLS_CERT`, `MOUNTAIN_TLS_KEY`). No mTLS client identity is
> configured for outbound HTTP.

---

## Compatibility 🔌

[**Air**][Air] 🪁 is designed to be compatible with:

| Target                      | Integration                                                                                                                                                            |
| --------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| [**Mountain**][Mountain] ⛰️ | Spawns [**Air**][Air] 🪁 from `AirStart` when `AirIntegration` is compiled and `Spawn` is not `0` or `false`; calls the 17 `AirService` RPCs over `gRPC` on port 50053 |
| [**Vine**][Vine] 🌿         | Uses `Proto/Air.proto` `gRPC` contracts for all inter-process communication; supplies route policy, session token, interceptor and optional TLS                        |
| [**Mist**][Mist] 🌫️         | Optional DNS isolation for outbound HTTP requests (`MistDNS` feature + `MistDNS=Enabled`)                                                                              |
| [**Cocoon**][Cocoon] 🦋     | Shares port allocation awareness - [`Cocoon`][Cocoon] occupies port 50052, [`Air`][Air] 🪁 occupies 50053                                                                  |
| [**Common**][Common] 🧑🏻‍🏭     | Uses shared telemetry, boundary rules and workspace types                                                                                                              |

---

## API Reference 📖

- **[Rust API Documentation](https://rust.documentation.air.editor.land/)** 📖
- [Architecture Overview](https://github.com/CodeEditorLand/Air/tree/Current/Documentation/GitHub/Architecture.md)
    - Module map, services, data flow and configuration
- [Deep Dive](https://github.com/CodeEditorLand/Air/tree/Current/Documentation/GitHub/DeepDive.md)
    - Detailed startup sequence, `gRPC` routing, and data flow

---

## Related Documentation 📖

- [Architecture Overview](https://github.com/CodeEditorLand/Air/tree/Current/Documentation/GitHub/Architecture.md)
    - Internal module structure
- [Deep Dive](https://github.com/CodeEditorLand/Air/tree/Current/Documentation/GitHub/DeepDive.md)
    - In-depth technical details
- [Air Documentation](https://github.com/CodeEditorLand/Air/tree/Current/Documentation/GitHub/README.md) -
  Element overview
- [Land Documentation](https://github.com/CodeEditorLand/Land/tree/Current/Documentation/GitHub/README.md) -
  Complete documentation index
- [Land Architecture](https://github.com/CodeEditorLand/Land/tree/Current/Documentation/GitHub/Architecture.md) -
  System architecture
- [BuildPipeline](https://github.com/CodeEditorLand/Land/tree/Current/Documentation/GitHub/BuildPipeline.md) -
  Build pipeline
- [**Mountain**][Mountain] ⛰️ - Main application process -
  [GitHub](https://github.com/CodeEditorLand/Mountain)
- [**Mist**][Mist] 🌫️ - DNS isolation for the private network -
  [GitHub](https://github.com/CodeEditorLand/Mist)
- [**Vine**][Vine] 🌿 - `gRPC` protocol layer -
  [GitHub](https://github.com/CodeEditorLand/Vine)
- [**Cocoon**][Cocoon] 🦋 - `Node.js` single-process `VS Code` extension host -
  [GitHub](https://github.com/CodeEditorLand/Cocoon)
- [**Grove**][Grove] 🌳 - `Rust`/`WASM` extension host -
  [GitHub](https://github.com/CodeEditorLand/Grove)
- [**Common**][Common] 🧑🏻‍🏭 - Shared types and abstractions -
  [GitHub](https://github.com/CodeEditorLand/Common)
- [**Cache**][Cache] 📦 - Process-wide caching -
  [GitHub](https://github.com/CodeEditorLand/Cache)
- [**Maintain**][Maintain] 💪🏻 - Maintenance toolkit -
  [GitHub](https://github.com/CodeEditorLand/Maintain)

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

[**Land**][Land] 🏞️ is proud to be an open-source endeavor. Our journey is
significantly supported by the organizations and projects that believe in the
future of open-source software.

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

**Project Maintainers:** Source Open
([Source/Open@Editor.Land](mailto:Source/Open@Editor.Land)) |
[GitHub Repository](https://github.com/CodeEditorLand/Air) |
[Report an Issue](https://github.com/CodeEditorLand/Air/issues)

---

## Reference Links 🔗

[Air]: https://github.com/CodeEditorLand/Air
[Cache]: https://github.com/CodeEditorLand/Cache
[Cocoon]: https://github.com/CodeEditorLand/Cocoon
[Common]: https://github.com/CodeEditorLand/Common
[Echo]: https://github.com/CodeEditorLand/Echo
[Editor]: https://github.com/DependencyCodeEditorLand/Editor
[Exchange]: https://github.com/CodeEditorLand/Exchange
[Grove]: https://github.com/CodeEditorLand/Grove
[Land]: https://github.com/CodeEditorLand/Land
[Maintain]: https://github.com/CodeEditorLand/Maintain
[Mist]: https://github.com/CodeEditorLand/Mist
[Mountain]: https://github.com/CodeEditorLand/Mountain
[Rest]: https://github.com/CodeEditorLand/Rest
[SideCar]: https://github.com/CodeEditorLand/SideCar
[Sky]: https://github.com/CodeEditorLand/Sky
[Vine]: https://github.com/CodeEditorLand/Vine
[Water]: https://github.com/CodeEditorLand/Water
[Wind]: https://github.com/CodeEditorLand/Wind
[Worker]: https://github.com/CodeEditorLand/Worker
