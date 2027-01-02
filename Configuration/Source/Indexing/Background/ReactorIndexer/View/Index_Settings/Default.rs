//! # LibraryAir::Indexing::Background::ReactorIndexer::View::Index_Settings::Default: default settings of one background indexing owner

impl Default for super::Struct {
	fn default() -> Self {
		Self {
			Enabled: false,

			Index_Directory: String::new(),

			Update_Interval: Duration::from_secs(1800),

			File_Types: Vec::new(),

			Max_Parallel: 1,

			Max_File_Size_Mb: 10,

			Watch_Paths: Vec::new(),
		}
	}
}

use std::time::Duration;
