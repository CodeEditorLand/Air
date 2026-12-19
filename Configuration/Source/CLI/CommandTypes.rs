//! # CLI::CommandTypes: schema index
//!
//! ## Contract
//!
//! - Declares `Command`, `ConfigCommand`, `DebugCommand`, `DiagnosticLevel`,
//!   `ValidationResult` and `PermissionLevel`.
//! - `MUST` keep every definition in its own child file; this index owns none.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its enum.
//!
//! Schema index: `CommandTypes` declares its child modules.

/// Top-level CLI command.
pub mod Command;

/// Configuration sub-commands.
pub mod ConfigCommand;

/// Debug sub-commands.
pub mod DebugCommand;

/// Diagnostic verbosity levels.
pub mod DiagnosticLevel;

/// Validation outcome.
pub mod ValidationResult;

/// Command permission levels.
pub mod PermissionLevel;
