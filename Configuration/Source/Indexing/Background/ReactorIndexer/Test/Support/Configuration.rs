//! # LibraryAir::Indexing::Background::ReactorIndexer::Test::Support::Configuration: build an application configuration whose indexing section points at a temp index directory

/// Build an application configuration whose indexing section points at a
/// temp index directory and accepts `.rs` files.
pub(in crate::Indexing::Runtime::Background::ReactorIndexer::Test) fn Fn(
	Root: &std::path::Path,

	Enabled: bool,
) -> crate::Configuration::AirConfiguration::ConfigurationAirConfiguration {
	let mut Config =
		crate::Configuration::AirConfiguration::ConfigurationAirConfiguration::default();

	Config.Indexing.Enabled = Enabled;

	Config.Indexing.IndexDirectory =
		Root.join("index").to_string_lossy().to_string();

	Config.Indexing.UpdateIntervalMinutes = 1;

	Config.Indexing.FileTypes = vec!["*.rs".to_string()];

	Config.Indexing.MaxParallelIndexing = 2;

	Config.Indexing.MaxFileSizeMb = 10;

	Config
}
