//! # crate::CLI::CommandTypes: schema index
//!
//! ## What this is
//!
//! Declares the children of this module. Every definition lives in its own
//! file beside this one; the index holds none of them.
//!
//! ## What it refuses
//!
//! - A definition at the index: each one has its own address, so this file
//!   cannot become a second home for any of them.
//!
//! Schema index: `CommandTypes` declares its child modules.

pub mod Command;

pub mod ConfigCommand;

pub mod DebugCommand;

pub mod DiagnosticLevel;

pub mod ValidationResult;

pub mod PermissionLevel;
