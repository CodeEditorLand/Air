# [Air][Air] 🪁 - Background Daemon Element

[`Air`][Air] 🪁 is the `Rust` background daemon of the [**Land**][Land] 🏞️ Code
Editor. It runs as a standalone sidecar process alongside
[`Mountain`][Mountain] ⛰️, serves the [`Vine`][Vine] 🌿 `AirService` `gRPC` API
and owns updates, resumable downloads, authentication and credential handling,
workspace indexing, health checks, configuration hot reload and telemetry.

Refer to [Architecture.md](./Architecture.md) for the module map, service
descriptions and data flow, and [DeepDive.md](./DeepDive.md) for the internals,
invariants and subsystem details.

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
or `false`, then connects through [`Vine`][Vine] 🌿 as `air-main` on
`[::1]:50053` by default.

[Air][Air] 🪁 is one of the 17 Land Elements. It is a background service, not
the editor shell: [`Rest`][Rest] ⛱️ owns the compiled VS Code tree,
[`Mountain`][Mountain] ⛰️ is the Tauri backend, [`Cocoon`][Cocoon] 🦋 hosts the
extension host and [`Cache`][Cache] 📦 provides process-wide caching inside
[`Mountain`][Mountain] ⛰️. There is no Output Element.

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
| Wire contract  | `Proto/Air.proto`; `Configuration/Build.rs` compiles it into Cargo's OUT_DIR as air.rs                                                      |
| Features       | default empty; optional `appimage`, `deb`, `rpm` and `MistDNS`                                                                              |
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
  endpoint, rejects same or older versions and versions below
  `min_compatible_version`, and can auto-download. `DownloadUpdate` validates
  disk space, reuses a matching `DownloadSession`, resumes a partial temp file
  with a `Range` header, verifies checksums and an optional Ed25519 signature,
  writes the signature to `<package>.sig`, then renames the temp file into
  place. `VerifyUpdate` and `ApplyUpdate` verify checksums, size, signature and
  the platform code signature (Windows Authenticode, macOS Gatekeeper/pkgutil,
  or on Linux a detached `.asc`/`.sig`; fail closed); a signed package fails
  closed when `LAND_UPDATE_PUBLIC_KEY` is unset. `RollbackHistory` keeps at
  most five versions. Update telemetry is logged only in debug builds.
- **Downloads.** The download manager uses HTTP `Range` resume, exponential
  backoff retries with a circuit breaker, a priority queue, a concurrency
  limiter, a token-bucket bandwidth limit, chunked parallel transfers for files
  of at least 50 MiB, optional disk-space checks and SHA-256 verification.
  `DownloadStream` streams 8 MiB chunks with `downloaded`, `total_size`,
  `completed` and `error` fields.
- **Authentication.** `AuthenticationService` loads or creates a JSON
  credentials store, generates an Ed25519 signing key and a 32-byte AES-256-GCM
  encryption key in memory, signs URL-safe session tokens, encrypts stored
  passwords with AES-256-GCM and runs a 300-second cleanup and save loop. The
  keys are not persisted, and `Authentication.MaxSessions` is stored but not
  enforced.
- **Indexing.** `FileIndexer` scans directories, extracts `Rust` and
  `TypeScript` symbols, stores a `FileIndex` and answers `Literal`, `Regex`,
  `Fuzzy` and `Exact` searches. The index is persisted as a file_index.json
  inside the configured index directory and populated on demand through
  `IndexFiles`. `RunDaemon` does not start the watcher and periodic re-index
  tasks in `Configuration/Source/Indexing/Background/`; callers start them
  through `StartAll`.
- **Plugins.** A plugin is a directory with a plugin.json manifest. Native
  executable entries run as child processes; JavaScript/TypeScript, `.wasm`,
  batch and other non-executable entries are manifest-only and their lifecycle
  hooks refuse. The sandbox configuration is advisory, permissions are not
  enforced, and crash detection is pull-based.
- **Configuration.** TOML configuration is loaded from [Air][Air] 🪁.toml under
  the platform config directory's [Air][Air] 🪁 folder or from an explicit
  `--Config` path. `ConfigurationManager` applies eleven `AIR_*` environment
  overrides, validates a Draft-07 schema subset, writes backups in
  `.ConfigBackups` and supports rollback. `ConfigHotReload` watches the file,
  debounces reloads at 500 ms, validates before swapping, retries with backoff
  and rolls back when auto-rollback is on. `Logging.ConsoleEnabled` is live;
  logging file, level, rotation and `gRPC.BindAddress` changes require a
  restart, and a bind-address change requests that restart.
- **Lifecycle.** `RunDaemon` initializes telemetry, parses arguments, validates
  the environment, loads configuration, acquires the PID lock, creates
  `ApplicationState`, starts hot reload and the core services, registers health
  checks, binds the [`Vine`][Vine] 🌿 server, starts connection and health
  monitors and writes the daemon state file. On SIGINT/SIGTERM or a `Restart`
  request it stops the server, aborts background tasks, stops services, releases
  the lock and removes the state file. `Restart` with an empty service
  relaunches the daemon with the same arguments; a named service restarts in
  place for `authentication`, `updates`, `downloader` or `indexing`.
- **Telemetry.** `RunDaemon` calls
  `Common::Telemetry::Initialize::Fn(Tier::Air)`. `DevLog::EmitOTLPSpan` posts a
  span through `Console::Telemetry::Emit::Traces::Span_Gated::Fn` with scope
  `air` only in debug builds. `NowNano` returns Unix-epoch nanoseconds. No
  analytics endpoint is called.

Land builds each Element as a single Variant through
`Maintain Build --Variant <name>`. [Air][Air] 🪁's assembly and boundary
declarations are checked by `cargo test -p Air --test Assembly` and
`cargo test -p Air --test Boundary`.

---

## Source Map 🗺️

| Area           | Path                                     | Role                                                                                                                                                                           |
| -------------- | ---------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| Crate root     | `Configuration/Source/Library.rs`        | Module tree, `Version`, `DefaultBindAddress`, `DefaultConfigFile`, `ProtocolVersion`, `AirError`, `Utility`                                                                    |
| Binary entry   | `Configuration/Source/Binary.rs`         | Runs `RunDaemon` on the `Tokio` runtime and shuts the logger down                                                                                                              |
| Boot support   | `Configuration/Source/Binary/Support/`   | `Address`, `CLI`, `Daemon`, `Log`, `Logging`, `MetricsExport` and `State` helpers                                                                                              |
| gRPC contract  | `Proto/Air.proto`                        | `AirService` with 17 RPCs                                                                                                                                                      |
| gRPC server    | `Configuration/Source/Vine/`             | `Generated.rs` includes the OUT_DIR bindings; `Configuration/Source/Vine/Server/` implements `AirService`; `Configuration/Source/Vine/Error/` holds compatibility constructors |
| gRPC client    | `Configuration/Source/Client/`           | `AirClient` and `AirServiceProvider` for CLI commands, scripts and tests                                                                                                       |
| Shared state   | `Configuration/Source/ApplicationState/` | Configuration, service statuses, connections, requests, metrics, resources and restart requests                                                                                |
| Configuration  | `Configuration/Source/Configuration/`    | TOML loading, schema validation, environment overrides, backups and hot reload                                                                                                 |
| Updates        | `Configuration/Source/Updates/`          | Check, download, verify, platform package install, rollback history and checksums                                                                                              |
| Downloader     | `Configuration/Source/Downloader/`       | Queue, chunks, retries, rate limit, checksums and statistics                                                                                                                   |
| Authentication | `Configuration/Source/Authentication/`   | Sessions, credentials, signing and encryption keys                                                                                                                             |
| Indexing       | `Configuration/Source/Indexing/`         | Scan, process, language parsers, state, store, watch and background tasks                                                                                                      |
| Health check   | `Configuration/Source/HealthCheck/`      | Probes, history, degradation levels and recovery actions                                                                                                                       |
| Plugins        | `Configuration/Source/Plugins/`          | `Contract`, `Model` and `Runtime`                                                                                                                                              |
| Security       | `Configuration/Source/Security/`         | Checksum verification, rate limiting, secure storage, secure bytes and audit                                                                                                   |
| Resilience     | `Configuration/Source/Resilience/`       | Retry, circuit breaker, bulkhead, timeout and orchestrator                                                                                                                     |
| Logging        | `Configuration/Source/Logging/`          | Context logger, rotation, sensitive-data filtering and structured entries                                                                                                      |
| Metrics        | `Configuration/Source/Metrics/`          | Process-wide counters and Prometheus text export                                                                                                                               |
| Tracing        | `Configuration/Source/Tracing/`          | In-memory span store, sampling and propagation contexts                                                                                                                        |
| Dev log        | `Configuration/Source/DevLog.rs`         | `dev_log!`, `otel_span!`, `NowNano`, `EmitOTLPSpan` and the console gate                                                                                                       |
| HTTP           | `Configuration/Source/HTTP.rs`           | `DNSPort`, `SecuredClient`, `SecuredClientBuilder` and `SecuredClientWithTimeout`                                                                                              |
| CLI            | `Configuration/Source/CLI/`              | `Start`, `Status`, `Restart`, `Config`, `Metrics`, `Logs` and `Debug` verbs; output formatting                                                                                 |
| Daemon         | `Configuration/Source/Daemon/`           | PID-file lock, status, exit codes, platform service files and install helpers                                                                                                  |
| Assembly       | `Configuration/Source/Assembly.rs`       | `Compositional::Element_Assembly!` declaration                                                                                                                                 |
| Boundary       | `Configuration/Source/Boundary.rs`       | Product-plane boundary gate                                                                                                                                                    |
| Local lexeme   | `Configuration/Source/Template.rs`       | Local `C` lexeme                                                                                                                                                               |
| Build          | `Configuration/Build.rs`                 | Compiles `Proto/Air.proto` and bakes the version                                                                                                                               |
| Tests          | `Test/Assembly.rs`, `Test/Boundary.rs`   | Assembly declaration and boundary gate tests                                                                                                                                   |
| Index card     | `Source/Template.rs`                     | Element index card source                                                                                                                                                      |

The `Configuration/Source/Binary/Support/Daemon/RunDaemon.rs` file is the boot
coordinator. `Configuration/Source/Configuration/HotReload/` contains the reload
manager under `Config` and the per-section validators under `gRPC`.
`Configuration/Source/Indexing/Background/` contains the watcher, debounce
processor and periodic re-index tasks; `RunDaemon` initializes `FileIndexer`
without starting them.

---

## Boundaries 🚫

- **Daemon, not the editor.** [Air][Air] 🪁 does not host the workbench, render
  UI, run the extension host or own the compiled VS Code tree. [`Rest`][Rest] ⛱️
  owns the compiled tree, [`Mountain`][Mountain] ⛰️ owns the Tauri backend and
  [`Cocoon`][Cocoon] 🦋 owns the extension host.
- **Server, not a [Mountain][Mountain] ⛰️ client.** [Air][Air] 🪁 serves
  `AirService` and does not call [`Mountain`][Mountain] ⛰️ over `gRPC`. Its
  `Configuration/Source/Client/` module is for CLI commands, scripts and tests;
  its outbound network access is HTTP through `Configuration/Source/HTTP.rs`.
- **[Vine][Vine] 🌿 boundary.** The [`Vine`][Vine] 🌿 server uses a session
  token (`VINE_AUTH_TOKEN`), route-policy assertion and optional TLS. The
  default bind address is loopback `[::1]:50053`;
  `Vine::Route::Guard::Assert_Bind` refuses a non-loopback address on
  loopback-only routes and requires TLS on remote routes.
- **No plugin isolation guarantee.** Plugin sandbox fields are advisory,
  permissions are not enforced and inter-plugin messages are refused by the
  trait default unless a plugin overrides `Message`. [Air][Air] 🪁 has no script
  or WASM plugin runtime.
- **No background resource enforcement.** `SetResourceLimits` stores caps and
  `CheckResourceLimits` compares them when asked; no background task enforces
  them. `UpdateResourceUsage` samples memory and CPU only.
- **No HTTP metrics endpoint.**
  `Configuration/Source/Binary/Support/MetricsExport/HandleMetricsRequest.rs`
  exists but `RunDaemon` does not call it and no /metrics endpoint is started.
- **No telemetry endpoint.** Telemetry is OTLP-only and opt-in in development
  builds. Update telemetry is serialized and logged only in debug builds; no
  analytics endpoint is called.
- **No generated source tree.** `Configuration/Build.rs` generates air.rs into
  Cargo's OUT_DIR; `Configuration/Source/Vine/Generated.rs` includes it.
  [Air][Air] 🪁 has no generated tree for the boundary gate to read.
- **No [Cache][Cache] 📦 dependency.** [`Cache`][Cache] 📦 runs inside
  [`Mountain`][Mountain] ⛰️; [Air][Air] 🪁 does not depend on it.
  [`Maintain`][Maintain] 💪🏻 is build-time tooling and is not linked into the
  daemon binary.
- **Runtime state locations.** [Air][Air] 🪁 writes under the platform config
  directory's [Air][Air] 🪁 folder (configuration, daemon state and logs), the
  configured download cache directory (updates, staging and backups), the
  configured credentials path and the configured index directory.

---

## Documentation 📚

- [Architecture.md](./Architecture.md) - module map, services, data flow,
  startup sequence and configuration
- [DeepDive.md](./DeepDive.md) - process model, core subsystems, integration
  points and configuration details

---

## Related Documentation 📖

- [Air Deep Dive](https://github.com/CodeEditorLand/Air/tree/Current/Documentation/GitHub/DeepDive.md)
- [Air Architecture](https://github.com/CodeEditorLand/Air/tree/Current/Documentation/GitHub/Architecture.md)
- [Common](https://github.com/CodeEditorLand/Common/tree/Current/Documentation/GitHub/Architecture.md) 🧑🏻‍🏭 -
  shared traits, boundary and telemetry
- [Mountain](https://github.com/CodeEditorLand/Mountain/tree/Current/Documentation/GitHub/Architecture.md) ⛰️ -
  main backend application; spawns and connects to [Air][Air] 🪁
- [Vine](https://github.com/CodeEditorLand/Vine/tree/Current/Documentation/GitHub/Architecture.md) 🌿 -
  `gRPC` protocol layer, route policy, session token and TLS
- [Mist](https://github.com/CodeEditorLand/Mist/tree/Current/Documentation/GitHub/Architecture.md) 🌫️ -
  optional local DNS resolver
- [Cache](https://github.com/CodeEditorLand/Cache/tree/Current/Documentation/GitHub/Architecture.md) 📦 -
  process-wide mmap and canonical-path caches
- [Land Architecture](https://github.com/CodeEditorLand/Land/tree/Current/Documentation/GitHub/Architecture.md) -
  system architecture
- [BuildPipeline](https://github.com/CodeEditorLand/Land/tree/Current/Documentation/GitHub/BuildPipeline.md) -
  build pipeline

---

**Project Maintainers:** Source Open
([Source/Open@Editor.Land](mailto:Source/Open@Editor.Land)) |
[GitHub Repository](https://github.com/CodeEditorLand/Air) |
[Report an Issue](https://github.com/CodeEditorLand/Air/issues)

---

## Reference Links 🔗

[Air]: https://GitHub.Com/CodeEditorLand/Air
[Cache]: https://GitHub.Com/CodeEditorLand/Cache
[Cocoon]: https://GitHub.Com/CodeEditorLand/Cocoon
[Common]: https://GitHub.Com/CodeEditorLand/Common
[Echo]: https://GitHub.Com/CodeEditorLand/Echo
[Editor]: https://GitHub.Com/DependencyCodeEditorLand/Editor
[Exchange]: https://GitHub.Com/CodeEditorLand/Exchange
[Grove]: https://GitHub.Com/CodeEditorLand/Grove
[Land]: https://GitHub.Com/CodeEditorLand/Land
[Maintain]: https://GitHub.Com/CodeEditorLand/Maintain
[Mist]: https://GitHub.Com/CodeEditorLand/Mist
[Mountain]: https://GitHub.Com/CodeEditorLand/Mountain
[Rest]: https://GitHub.Com/CodeEditorLand/Rest
[SideCar]: https://GitHub.Com/CodeEditorLand/SideCar
[Sky]: https://GitHub.Com/CodeEditorLand/Sky
[Vine]: https://GitHub.Com/CodeEditorLand/Vine
[Water]: https://GitHub.Com/CodeEditorLand/Water
[Wind]: https://GitHub.Com/CodeEditorLand/Wind
[Worker]: https://GitHub.Com/CodeEditorLand/Worker
