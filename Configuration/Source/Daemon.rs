//! # Air::Daemon: the daemon subsystem
//!
//! ## What this is
//!
//! The module interface for Air's daemon subsystem; it declares
//! `DaemonManager`, `DaemonStatus`, `ExitCode`, `Platform` and `PlatformInfo`
//! and holds no definition of its own.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a declaration file; the daemon manager owns
//!   lifecycle failures.
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod DaemonManager;

pub mod DaemonStatus;

pub mod ExitCode;

pub mod Platform;

pub mod PlatformInfo;
