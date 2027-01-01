//! # CLI::CommandTypes::PermissionLevel: minimum privilege for a command
//!
//! ## Contract
//!
//! - `Enum { User, Admin }`: the two privilege levels a command can require.
//!
//! ## Limits
//!
//! - Carries no enforcement: the binary does not gate commands on this level;
//!   `Admin` is advisory metadata for callers.

/// Minimum privilege required to execute a command.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CommandTypesPermissionLevel {

	/// Ordinary user privileges.
	User,

	/// Elevated administrator privileges.
	Admin,
}
