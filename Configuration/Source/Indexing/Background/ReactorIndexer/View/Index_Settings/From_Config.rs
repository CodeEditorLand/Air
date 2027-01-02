//! # LibraryAir::Indexing::Background::ReactorIndexer::View::Index_Settings::From_Config: build settings from the live indexing configuration

impl super::Struct {
	/// Build settings from the live application configuration and the watch
	/// paths supplied by the caller.
	pub fn From_Config(
		Config: &IndexingConfig,

		Watch_Paths: Vec<PathBuf>,
	) -> Self {
		Self {
			Enabled: Config.Enabled,

			Index_Directory: Config.IndexDirectory.clone(),

			Update_Interval: Duration::from_secs(
				u64::from(Config.UpdateIntervalMinutes.max(1)) * 60,
			),

			File_Types: Config.FileTypes.clone(),

			Max_Parallel: Config.MaxParallelIndexing.max(1) as usize,

			Max_File_Size_Mb: Config.MaxFileSizeMb,

			Watch_Paths,
		}
	}
}

use std::path::PathBuf;

use std::time::Duration;

use crate::Configuration::AirConfiguration::Default4::IndexingConfig::IndexingConfiguration as IndexingConfig;
