//! # Tracing::TraceGenerator::InitializeDefault: initialize tracing with the default configuration

/// Initialize tracing with the default configuration.
///
/// Calls `Initialize::Fn(None)`, which installs a default generator only if
/// none is installed yet.
pub fn Fn() -> crate::Result<()> { super::Initialize::Fn(None) }
