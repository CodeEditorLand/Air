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
#[path = "CommandTypes/Command.rs"]
pub mod Command;

/// Configuration sub-commands.
#[path = "CommandTypes/ConfigCommand.rs"]
pub mod ConfigCommand;

/// Debug sub-commands.
#[path = "CommandTypes/DebugCommand.rs"]
pub mod DebugCommand;

/// Diagnostic verbosity levels.
#[path = "CommandTypes/DiagnosticLevel.rs"]
pub mod DiagnosticLevel;

/// Validation outcome.
#[path = "CommandTypes/ValidationResult.rs"]
pub mod ValidationResult;

/// Command permission levels.
#[path = "CommandTypes/PermissionLevel.rs"]
pub mod PermissionLevel;
