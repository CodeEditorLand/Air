//! # CLI::Run::ConfigCommand: map a config operation

/// Map one `Config` operation and its flags to a `ConfigCommand`.
pub(super) fn Fn(
	Operation: ConfigOperation,

	Key: Option<String>,

	Value: Option<String>,

	Validate: bool,

	JSON: bool,

	Path: Option<PathBuf>,
) -> Result<ConfigCommand, String> {
	match Operation {
		ConfigOperation::Get => {
			let Key = Key
				.ok_or_else(|| String::from("Config Get needs --Key <key>"))?;

			Ok(ConfigCommand::Get { key: Key })
		},

		ConfigOperation::Set => {
			let Key = Key
				.ok_or_else(|| String::from("Config Set needs --Key <key>"))?;

			let Value = Value.ok_or_else(|| {
				String::from("Config Set needs --Value <value>")
			})?;

			Ok(ConfigCommand::Set { key: Key, value: Value })
		},

		ConfigOperation::Reload => {
			Ok(ConfigCommand::Reload { validate: Validate })
		},

		ConfigOperation::Show => Ok(ConfigCommand::Show { json: JSON }),

		ConfigOperation::Validate => {
			Ok(ConfigCommand::Validate {
				path: Path.map(|Each| Each.display().to_string()),
			})
		},
	}
}

use std::path::PathBuf;

use crate::CLI::{
	CommandTypes::ConfigCommand::ConfigurationCommand as ConfigCommand,
	Verb::ConfigOperation::ConfigurationOperation as ConfigOperation,
};
