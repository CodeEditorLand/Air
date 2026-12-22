//! # CLI::CommandTypes::PermissionLevel: minimum privilege for a command
//!
//! ## Contract
//!
//! - `Enum { User, Admin }`: the two privilege levels a command can require.
//!
//! ## Limits
//!
//! - Carries no enforcement: `CLIHandler::CheckPermission` only logs a warning
//!   for `Admin` and still allows the command.

/// Minimum privilege required to execute a command.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Enum {

	/// Ordinary user privileges.
	User,

	/// Elevated administrator privileges.
	Admin,
}
