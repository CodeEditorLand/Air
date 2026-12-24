//! # LibraryAir::Updates::Lifecycle: update lifecycle records
//!
//! ## Contract
//!
//! - `DownloadSession`, `InstallationStatus`, `RollbackHistory` and
//!   `RollbackState`: the resumable download, installation state machine and
//!   rollback records.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its record.

pub mod DownloadSession;

pub mod InstallationStatus;

pub mod RollbackHistory;

pub mod RollbackState;
