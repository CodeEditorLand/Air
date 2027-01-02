//! # LibraryAir::Binary::Logging::InitializeLogging: initialize logging from the environment only; used for CLI commands and as the fallback when no configuration is available

/// Initialize logging from the environment only; used for CLI commands and as
/// the fallback when no configuration is available.
pub(crate) fn Fn() { InitializeLoggingWithConfig(None); }

use crate::*;
use super::InitializeLoggingWithConfig::Fn as InitializeLoggingWithConfig;
