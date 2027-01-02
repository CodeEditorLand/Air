//! # LibraryAir::DevLog::ConsoleEnabledState: live `Logging.ConsoleEnabled` gate for `dev_log!`

/// Live `Logging.ConsoleEnabled` gate for `dev_log!`.
pub(super) static Const: AtomicBool = AtomicBool::new(true);

use std::sync::atomic::AtomicBool;
