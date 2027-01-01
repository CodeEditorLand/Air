# [`Air`][Air] 🪁 - Background Daemon Element

[`Air`][Air] 🪁 is the `Rust` background daemon of the [**Land**][Land] 🏞️ Code
Editor. It runs as a standalone sidecar process alongside
[`Mountain`][Mountain] ⛰️, serves the [`Vine`][Vine] 🌿 `AirService` gRPC API
and owns updates, resumable downloads, authentication and credential handling,
workspace indexing, health checks, configuration hot reload and telemetry.

Refer to [Architecture.md][AirArch] for the responsibility, boundaries,
components, interfaces and flows. Refer to [DeepDive.md][AirDeep] for the
implementation paths, lifecycle, invariants and maintenance notes.

---

## Table of Contents 📑

1. [Overview](#overview)
2. [Shape](#shape)
3. [Source Map](#source-map)
4. [Boundaries](#boundaries)
5. [Documentation](#documentation)
6. [Related Documentation](#related-documentation)

---

## Overview 📋

[**Air**][Air] 🪁 is a persistent `Rust` daemon that keeps the main editor
process responsive by moving update checks, downloads, cryptographic work and
workspace indexing off the editor thread. [`Mountain`][Mountain] ⛰️ spawns it as
a sidecar when the `AirIntegration` feature is compiled and `Spawn` is not `0`
or `false`. It then connects through [`Vine`][Vine] 🌿 as `air-main` on
`[::1]:50053` by default.

[`Air`][Air] 🪁 is one of the 17 Land Elements. It is a background service, not
the editor shell: [`Rest`][Rest] ⛱️ owns the compiled VS Code tree,
[`Mountain`][Mountain] ⛰️ is the Tauri backend, [`Cocoon`][Cocoon] 🦋 hosts the
extension host and [`Cache`][Cache] 📦 provides process-wide caching inside
[`Mountain`][Mountain] ⛰️. [`Water`][Water] 💧 is a retired research archive
excluded from the root Cargo workspace. There is no Output Element.

The daemon exposes one service, `AirService`, with seventeen RPCs covering
authentication, updates, downloads, indexing, monitoring, resources,
configuration and lifecycle. The contract is `Proto/Air.proto`.

---

## Shape 🧭

| Property       | Value                                                                                                                                       |
| -------------- | ------------------------------------------------------------------------------------------------------------------------------------------- |
| Language       | `Rust` (edition 2024)                                                                                                                       |
| Library target | `LibraryAir`, rooted at `Configuration/Source/Library.rs`                                                                                   |
| Binary target  | [`Air`][Air] 🪁, rooted at `Configuration/Source/Binary.rs`                                                                                 |
| Layout         | `Configuration/Source/` for code, `Proto/` for the contract, `Test/` for integration tests                                                  |
| Wire contract  | `Proto/Air.proto`; `Configuration/Build.rs` compiles it into Cargo's OUT_DIR as `air.rs`                                                    |
| Features       | default empty; optional `appimage`, `deb`, `rpm`, `MistDNS` and `ReactorIndexing`                                                           |
| Runtime        | one process, one `Tokio` runtime; PID-file singleton check                                                                                  |
| gRPC           | `AirService` (17 RPCs), default `[::1]:50053`; [`Vine`][Vine] 🌿 session token, route policy and optional TLS                               |
| Services       | `Updates`, `Downloader`, `Authentication`, `Indexing`, `HealthCheck`, `Configuration`, `Plugins`, `Security`, `Resilience`, `CLI`, `Daemon` |
| Observability  | `Logging`, `Metrics`, `Tracing`, `HealthCheck` and the separate `DevLog`                                                                    |
| Telemetry      | OTLP only, opt-in in development builds; no analytics endpoint is called                                                                    |
| Assembly       | `Configuration/Source/Assembly.rs`: eight materials, requires `clock` and `socket`, provides `daemon`                                       |
| Boundary       | `Configuration/Source/Boundary.rs`: product-plane gate delegated to `Common::Boundary`                                                      |
| Tests          | `Test/Assembly.rs`, `Test/Boundary.rs` and in-crate `#[cfg(test)]` modules                                                                  |

Key behaviours in the source:

- **Updates.** `CheckForUpdates` fetches the configured update server's check
  endpoint. It rejects same or older versions and versions below
  `min_compatible_version`, and it can auto-download when `Updates.AutoDownload`
  is enabled. `DownloadUpdate` validates disk space, reuses a matching
  `DownloadSession`, resumes a partial temp file with a `Range` header, verifies
  checksums and an optional Ed25519 signature, then renames the temp file into
  place. `VerifyUpdate` and `ApplyUpdate` verify checksums, size, signature and
  the platform code signature (Windows Authenticode, macOS Gatekeeper/pkgutil,
  or on Linux a detached `.asc`/`.sig`; fail closed). A signed package fails
  closed when `LAND_UPDATE_PUBLIC_KEY` is unset. `RollbackHistory` keeps at most
  five versions. Update telemetry is logged only in debug builds.
- **Downloads.** The download manager uses HTTP `Range` resume, exponential
  backoff retries with a circuit breaker, a priority queue, a concurrency
  limiter, a token-bucket bandwidth limit and chunked parallel transfers for
  files of at least 50 MiB. It performs optional disk-space checks and SHA-256
  verification. `DownloadStream` streams 8 MiB chunks with `downloaded`,
  `total_size`, `completed` and `error` fields.
- **Authentication.** `AuthenticationService` loads or creates a JSON
  credentials store. It generates an Ed25519 signing key and a 32-byte
  AES-256-GCM encryption key in memory and signs URL-safe session tokens. Stored
  passwords are encrypted with AES-256-GCM. A 300-second cleanup and save loop
  runs in the background. The keys are not persisted, and
  `Authentication.MaxSessions` is stored but not enforced.
- **Indexing.** `FileIndexer` scans directories, extracts `Rust` and
  `TypeScript` symbols, stores a `FileIndex` and answers `Literal`, `Regex`,
  `Fuzzy` and `Exact` searches. The index is persisted as `file_index.json`
  inside the configured index directory and populated on demand through
  `IndexFiles`. `RunDaemon` does not start the watcher and periodic re-index
  tasks in `Configuration/Source/Indexing/Background/`; callers start them
  through `StartAll`. The optional `ReactorIndexing` feature adds an opt-in
  single-owner `ReactorIndexer` selected by the `LAND_REACTOR_INDEXING`
  environment variable.
- **Plugins.** A plugin is a directory with a `plugin.json` manifest. Native
  executable entries run as child processes. JavaScript/TypeScript, `.wasm`,
  batch and other non-executable entries are manifest-only, and their lifecycle
  hooks refuse. The sandbox configuration is advisory, permissions are not
  enforced, and crash detection is pull-based.
- **Configuration.** TOML configuration is loaded from [`Air`][Air] 🪁.toml
  under the platform config directory's [`Air`][Air] 🪁 folder or from an
  explicit `--Config` path. `ConfigurationManager` applies eleven `AIR_*`
  environment overrides, validates a Draft-07 schema subset, writes backups in
  `.ConfigBackups` and supports rollback. `ConfigHotReload` watches the file,
  debounces reloads at 500 ms, validates before swapping, retries with backoff
  and rolls back when auto-rollback is on. `Logging.ConsoleEnabled` is live.
  Logging file, level, rotation and `gRPC.BindAddress` changes require a
  restart, and a bind-address change requests that restart.
- **Lifecycle.** `RunDaemon` initializes telemetry, parses arguments, validates
  the environment, loads configuration, acquires the PID lock and creates
  `ApplicationState`. It then starts hot reload and the core services, registers
  health checks, binds the [`Vine`][Vine] 🌿 server, starts connection and
  health monitors and writes the daemon state file. On SIGINT/SIGTERM or a
  `Restart` request it stops the server, aborts background tasks, stops
  services, releases the lock and removes the state file. `Restart` with an
  empty service relaunches the daemon with the same arguments; a named service
  restarts in place for `authentication`, `updates`, `downloader` or `indexing`.
- **Telemetry.** `RunDaemon` calls
  `Common::Telemetry::Initialize::Fn(TelemetryTier::Air)`.
  `DevLog::EmitOTLPSpan` posts a span through
  `Console::Telemetry::Emit::Traces::Span_Gated::Fn` with scope `air`, only in
  debug builds. `NowNano` returns Unix-epoch nanoseconds. No analytics endpoint
  is called.

Land builds each Element as a single Variant through
`Maintain Build --Variant <name>`. [`Air`][Air] 🪁's assembly and boundary
declarations are checked by `cargo test -p Air --test Assembly` and
`cargo test -p Air --test Boundary`.

---

## Source Map 🗺️

| Area                 | Path                                              | Role                                                                                                                       |
| -------------------- | ------------------------------------------------- | -------------------------------------------------------------------------------------------------------------------------- |
| Crate root           | `Configuration/Source/Library.rs`                 | Module tree, `Version`, `DefaultBindAddress`, `DefaultConfigFile`, `ProtocolVersion`, `AirError`, `Utility`                |
| Binary entry         | `Configuration/Source/Binary.rs`                  | Runs `RunDaemon` on the `Tokio` runtime and shuts the logger down                                                          |
| Boot support         | `Configuration/Source/Binary/Support/`            | `Address`, `CLI`, `Daemon`, `Log`, `Logging`, `MetricsExport` and `State` helpers                                          |
| gRPC contract        | `Proto/Air.proto`                                 | `AirService` with 17 RPCs                                                                                                  |
| gRPC server          | `Configuration/Source/Vine/`                      | `Generated.rs` includes the OUT_DIR bindings; `Server/` implements `AirService`; `Error/` holds compatibility constructors |
| gRPC client          | `Configuration/Source/Client/`                    | `AirClient` and `AirServiceProvider` for CLI commands, scripts and tests                                                   |
| Shared state         | `Configuration/Source/ApplicationState/`          | Configuration, service statuses, connections, requests, metrics, resources and restart requests                            |
| Configuration        | `Configuration/Source/Configuration/`             | TOML loading, schema validation, environment overrides, backups and hot reload                                             |
| Updates              | `Configuration/Source/Updates/`                   | Check, download, verify, platform package install, rollback history and checksums                                          |
| Downloader           | `Configuration/Source/Downloader/`                | Queue, chunks, retries, rate limit, checksums and statistics                                                               |
| Authentication       | `Configuration/Source/Authentication/`            | Sessions, credentials, signing and encryption keys                                                                         |
| Indexing             | `Configuration/Source/Indexing/`                  | Scan, process, language parsers, state, store, watch, background tasks and the opt-in `ReactorIndexer`                     |
| Health check         | `Configuration/Source/HealthCheck/`               | Probes, history, degradation levels and recovery actions                                                                   |
| Plugins              | `Configuration/Source/Plugins/`                   | `Contract`, `Model` and `Runtime`                                                                                          |
| Security             | `Configuration/Source/Security/`                  | Checksum verification, rate limiting, secure storage, secure bytes and audit                                               |
| Resilience           | `Configuration/Source/Resilience/`                | Retry, circuit breaker, bulkhead, timeout and orchestrator                                                                 |
| Logging              | `Configuration/Source/Logging/`                   | Context logger, rotation, sensitive-data filtering and structured entries                                                  |
| Metrics              | `Configuration/Source/Metrics/`                   | Process-wide counters and Prometheus text export                                                                           |
| Tracing              | `Configuration/Source/Tracing/`                   | In-memory span store, sampling and propagation contexts                                                                    |
| Dev log              | `Configuration/Source/DevLog.rs`                  | `dev_log!`, `otel_span!`, `NowNano`, `EmitOTLPSpan` and the console gate                                                   |
| HTTP                 | `Configuration/Source/HTTP.rs`                    | `DNSPort`, `SecuredClient`, `SecuredClientBuilder` and `SecuredClientWithTimeout`                                          |
| CLI                  | `Configuration/Source/CLI/`                       | `Start`, `Status`, `Restart`, `Config`, `Metrics`, `Logs` and `Debug` verbs; output formatting                             |
| Daemon               | `Configuration/Source/Daemon/`                    | PID-file lock, status, exit codes, platform service files and install helpers                                              |
| Assembly             | `Configuration/Source/Assembly.rs`                | `Compositional::Element_Assembly!` declaration                                                                             |
| Boundary             | `Configuration/Source/Boundary.rs`                | Product-plane boundary gate                                                                                                |
| Local lexeme         | `Configuration/Source/Template.rs`                | Local `C` lexeme                                                                                                           |
| Generated projection | `Configuration/Generated/ContributionLanguage.rs` | Upstream extension media types emitted by Maintain                                                                         |
| Build                | `Configuration/Build.rs`                          | Compiles `Proto/Air.proto` and bakes the version                                                                           |
| Tests                | `Test/Assembly.rs`, `Test/Boundary.rs`            | Assembly declaration and boundary gate tests                                                                               |
| Index card           | `Source/Template.rs`                              | Element index card source                                                                                                  |

The `Configuration/Source/Binary/Support/Daemon/RunDaemon.rs` file is the boot
coordinator. `Configuration/Source/Configuration/HotReload/` contains the reload
manager under `Config` and the per-section validators under `gRPC`.
`Configuration/Source/Indexing/Background/` contains the watcher, debounce
processor, periodic re-index tasks and the opt-in `ReactorIndexer`; `RunDaemon`
initializes `FileIndexer` without starting them.

---

## Boundaries 🚫

- **Daemon, not the editor.** [`Air`][Air] 🪁 does not host the workbench,
  render UI, run the extension host or own the compiled VS Code tree.
  [`Rest`][Rest] ⛱️ owns the compiled tree, [`Mountain`][Mountain] ⛰️ owns the
  Tauri backend and [`Cocoon`][Cocoon] 🦋 owns the extension host.
- **Server, not a [`Mountain`][Mountain] ⛰️ client.** [`Air`][Air] 🪁 serves
  `AirService` and does not call [`Mountain`][Mountain] ⛰️ over gRPC. Its
  `Configuration/Source/Client/` module is for CLI commands, scripts and tests.
  Its outbound network access is HTTP through `Configuration/Source/HTTP.rs`.
- **[`Vine`][Vine] 🌿 boundary.** The [`Vine`][Vine] 🌿 server uses a session
  token (`VINE_AUTH_TOKEN`), route-policy assertion and optional TLS. The
  default bind address is loopback `[::1]:50053`.
  `Vine::Route::Guard::Assert_Bind` refuses a non-loopback address on
  loopback-only routes and requires TLS on remote routes.
- **No plugin isolation guarantee.** Plugin sandbox fields are advisory and
  permissions are not enforced. Inter-plugin messages are refused by the trait
  default unless a plugin overrides `Message`. [`Air`][Air] 🪁 has no script or
  WASM plugin runtime.
- **No background resource enforcement.** `SetResourceLimits` stores caps and
  `CheckResourceLimits` compares them when asked; no background task enforces
  them. `UpdateResourceUsage` samples memory and CPU only.
- **No HTTP metrics endpoint.**
  `Configuration/Source/Binary/Support/MetricsExport/HandleMetricsRequest.rs`
  exists, but `RunDaemon` does not call it and no `/metrics` endpoint is
  started.
- **No telemetry endpoint.** Telemetry is OTLP-only and opt-in in development
  builds. Update telemetry is serialized and logged only in debug builds; no
  analytics endpoint is called.
- **Generated projection only.** `Configuration/Build.rs` generates `air.rs`
  into Cargo's OUT_DIR and `Configuration/Source/Vine/Generated.rs` includes it.
  The only checked-in generated projection is
  `Configuration/Generated/ContributionLanguage.rs`; [`Air`][Air] 🪁 has no
  generated tree for the boundary gate to read.
- **No [`Cache`][Cache] 📦 dependency.** [`Cache`][Cache] 📦 runs inside
  [`Mountain`][Mountain] ⛰️; [`Air`][Air] 🪁 does not depend on it.
  [`Maintain`][Maintain] 💪🏻 is build-time tooling and is not linked into the
  daemon binary.
- **Runtime state locations.** [`Air`][Air] 🪁 writes under the platform config
  directory's [`Air`][Air] 🪁 folder (configuration, daemon state and logs). It
  also writes to the configured download cache directory (updates, staging and
  backups), the configured credentials path and the configured index directory.

---

## Documentation 📚

- [Architecture.md][AirArch] - responsibility, boundaries, components,
  interfaces, data flow, startup sequence and configuration
- [DeepDive.md][AirDeep] - implementation paths, lifecycle, invariants and
  maintenance notes

---

## Related Documentation 📖

- [Cache Architecture][CacheArch] 📦 - process-wide mmap and canonical-path
  caches
- [Common Architecture][CommonArch] 🧑🏻‍🏭 - shared contracts, boundary and
  telemetry
- [Echo Architecture][EchoArch] 📣 - work-stealing task scheduler
- [Mountain Architecture][MountainArch] ⛰️ - main backend application; spawns
  and connects to [`Air`][Air] 🪁
- [Vine Architecture][VineArch] 🌿 - gRPC protocol layer, route policy, session
  token and TLS
- [Mist Architecture][MistArch] 🌫️ - optional local DNS resolver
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
