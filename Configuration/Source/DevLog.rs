//! # LibraryAir::DevLog: tag-filtered development logging
//!
//! ## Contract
//!
//! - `dev_log!(<Tag>, <Format>, ...)`: writes a tagged line through
//!   `Console::DevLog::Write::Fn::Fn` only when `<Tag>` is enabled. The body is
//!   compiled only in debug builds (`#[cfg(debug_assertions)]`), so a release
//!   build carries no format string, tag lookup or call for a dev-log site.
//! - `otel_span!(<Name>, <Start>[, <Attrs>])`: emits an OTLP span from
//!   `<Start>` to now for an Air handler.
//! - `NowNano() -> u64`: wall-clock nanoseconds since the UNIX epoch.
//! - `EmitOTLPSpan(<Name>, <StartNano>, <EndNano>, <Attributes>)`: posts a span
//!   through `Console::Telemetry::Emit::Traces::Span_Gated::Fn` with scope
//!   `air`; a no-op when `debug_assertions` is off.
//! - `MUST` honour the `Trace` environment variable (`all`, `short`, or a
//!   comma-separated tag list such as `lifecycle,grpc`) through
//!   `Console::DevLog::Filter::IsEnabled::Fn`.
//! - `SetConsoleEnabled(<enabled>)` updates the live `Logging.ConsoleEnabled`
//!   gate: when false, `dev_log!` emits nothing even when the tag is enabled.
//! - `MUST NOT` print when `Trace` leaves the tag disabled (mechanism: the
//!   `IsEnabled` guard in `dev_log!`).
//!
//! ## Limits
//!
//! - Span emission (`otel_span!`) is compiled out of release builds by
//!   `#[cfg(debug_assertions)]`; nothing guarantees a collector is listening.
//! - Tags cover `vfs`, `ipc`, `config`, `lifecycle`, `storage`, `extensions`,
//!   `update`, `grpc`, `indexing`, `http`, `daemon`, `security`, `metrics`,
//!   `air`, `resilience` and `bootstrap`; an unknown tag is left to
//!   `Console::DevLog` to reject or ignore.

pub mod ConsoleEnabled;

pub mod ConsoleEnabledState;

pub mod DevLog;

pub mod EmitOTLPSpan;

pub mod NowNano;

pub mod OTelSpan;

pub mod SetConsoleEnabled;

#[cfg(test)]
mod Test;
