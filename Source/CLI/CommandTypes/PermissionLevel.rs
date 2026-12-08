//! # crate::CLI::CommandTypes::PermissionLevel: Minimum privilege required to execute a command.
//!
//! ## What this is
//!
//! Minimum privilege required to execute a command.
//!
//! ## What it refuses
//!
//! - A second home: this definition lives in this file alone, so it cannot
//!   drift from a copy elsewhere in the module.

/// Minimum privilege required to execute a command.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PermissionLevel {
	User,

	Admin,
}
