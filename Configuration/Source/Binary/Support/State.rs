//! # LibraryAir::Binary::State: daemon runtime state file

//! ## Contract
//!
//! - `DaemonStateFilePath`, `ReadDaemonState`, `DaemonConfigPathFromState`,
//!   `WriteDaemonState` and `RemoveDaemonState`: read, write and remove the
//!   `<config_dir>/Air/daemon-state.json` runtime state file.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns one operation.

pub mod DaemonStateFilePath;

pub mod ReadDaemonState;

pub mod DaemonConfigPathFromState;

pub mod WriteDaemonState;

pub mod RemoveDaemonState;
