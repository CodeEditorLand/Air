//! # LibraryAir::Binary::CLI::ConfigurationSectionUpdates: build one key/value update map per configuration section from `Config`

/// Build one key/value update map per configuration section from `Config`.
pub(crate) fn Fn(
	Config: &ConfigurationAirConfiguration,
) -> Vec<(&'static str, BBTreeMap<String, String>)> {
	crate::Configuration::Section::All_Sections(Config)
}

use bbtree::unsync::BBTreeMap;

use crate::*;
