//! # Daemon::Platform: which platform the daemon is on
//!
//! ## What this is
//!
//! The four platforms the daemon recognises - Linux, macOS, Windows - plus the
//! case where it recognises none.
//!
//! ## What it refuses
//!
//! - A guess: `Unknown` is a state in its own right, so an unrecognised
//!   platform is reported rather than assumed to be Linux.

/// Platform enum
#[derive(Debug, Clone, PartialEq)]
pub enum Platform {
	Linux,

	MacOS,

	Windows,

	Unknown,
}
