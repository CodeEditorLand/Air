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

#[path = "State/DaemonStateFilePath.rs"]
pub mod DaemonStateFilePath;

#[path = "State/ReadDaemonState.rs"]
pub mod ReadDaemonState;

#[path = "State/DaemonConfigPathFromState.rs"]
pub mod DaemonConfigPathFromState;

#[path = "State/WriteDaemonState.rs"]
pub mod WriteDaemonState;

#[path = "State/RemoveDaemonState.rs"]
pub mod RemoveDaemonState;
