//! # crate::CLI::CommandTypes::ConfigCommand: Configuration management sub-commands.
//!
//! ## What this is
//!
//! Configuration management sub-commands.
//!
//! ## What it refuses
//!
//! - A second home: this definition lives in this file alone, so it cannot
//!   drift from a copy elsewhere in the module.

/// Configuration management sub-commands.
#[derive(Debug, Clone)]
pub enum ConfigCommand {
	Get { key:String },

	Set { key:String, value:String },

	Reload { validate:bool },

	Show { json:bool },

	Validate { path:Option<String> },
}
