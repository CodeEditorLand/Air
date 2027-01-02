//! # LibraryAir::DevLog::NowNano: wall-clock nanoseconds since the UNIX epoch (shared `Console::Telemetry`)

/// Wall-clock nanoseconds since the UNIX epoch (shared `Console::Telemetry`).
pub fn Fn() -> u64 { Console::Telemetry::Emit::Timestamp::Fn() }
