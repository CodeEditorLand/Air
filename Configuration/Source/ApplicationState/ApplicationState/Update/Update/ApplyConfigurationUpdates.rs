//! # ApplicationState::ApplicationState::Update::Update::ApplyConfigurationUpdates: apply `Updates` to `Config` for `Section`; unknown keys and malformed values are refused with `AirError::Configuration`

impl ApplicationStateApplicationState {
	/// Apply `Updates` to `Config` for `Section`; unknown keys and malformed
	/// values are refused with `AirError::Configuration`.
	pub fn ApplyConfigurationUpdates(
		Config: &mut AirConfig,

		Section: &str,

		Updates: &BBTreeMap<String, String>,
	) -> Result<()> {
		crate::Configuration::Section::Apply(Config, Section, Updates)
	}
}

use bbtree::unsync::BBTreeMap;

use crate::{
	ApplicationState::ApplicationState::ApplicationStateApplicationState,
	Configuration::AirConfiguration::ConfigurationAirConfiguration as AirConfig,
	Result,
};
