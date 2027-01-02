//! # LibraryAir::Binary::Trace: logs a checkpoint message at lifecycle level with context tracking

/// Logs a checkpoint message at lifecycle level with context tracking
macro_rules! Trace {

    ($($arg:tt)*) => {{

        dev_log!("lifecycle", $($arg)*);
    }};
}

use LibraryAir::dev_log;
