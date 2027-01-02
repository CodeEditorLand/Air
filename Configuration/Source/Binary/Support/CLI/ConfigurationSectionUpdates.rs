//! # LibraryAir::Binary::CLI::ConfigurationSectionUpdates: build one key/value update map per configuration section from `Config`

/// Build one key/value update map per configuration section from `Config`.
pub(crate) fn Fn(
	Config: &ConfigurationAirConfiguration,
) -> Vec<(&'static str, BBTreeMap<String, String>)> {
	let mut Sections = Vec::new();

	let mut gRPC = BBTreeMap::new();

	gRPC.insert("bind_address".to_string(), Config.gRPC.BindAddress.clone());

	gRPC.insert(
		"max_connections".to_string(),
		Config.gRPC.MaxConnections.to_string(),
	);

	gRPC.insert(
		"request_timeout_secs".to_string(),
		Config.gRPC.RequestTimeoutSecs.to_string(),
	);

	Sections.push(("grpc", gRPC));

	let mut Authentication = BBTreeMap::new();

	Authentication.insert(
		"enabled".to_string(),
		Config.Authentication.Enabled.to_string(),
	);

	Authentication.insert(
		"credentials_path".to_string(),
		Config.Authentication.CredentialsPath.clone(),
	);

	Authentication.insert(
		"token_expiration_hours".to_string(),
		Config.Authentication.TokenExpirationHours.to_string(),
	);

	Authentication.insert(
		"max_sessions".to_string(),
		Config.Authentication.MaxSessions.to_string(),
	);

	Sections.push(("authentication", Authentication));

	let mut Updates = BBTreeMap::new();

	Updates.insert("enabled".to_string(), Config.Updates.Enabled.to_string());

	Updates.insert(
		"check_interval_hours".to_string(),
		Config.Updates.CheckIntervalHours.to_string(),
	);

	Updates.insert(
		"update_server_url".to_string(),
		Config.Updates.UpdateServerURL.clone(),
	);

	Updates.insert(
		"auto_download".to_string(),
		Config.Updates.AutoDownload.to_string(),
	);

	Updates.insert(
		"auto_install".to_string(),
		Config.Updates.AutoInstall.to_string(),
	);

	Updates.insert("channel".to_string(), Config.Updates.Channel.clone());

	Sections.push(("updates", Updates));

	let mut Downloader = BBTreeMap::new();

	Downloader
		.insert("enabled".to_string(), Config.Downloader.Enabled.to_string());

	Downloader.insert(
		"max_concurrent_downloads".to_string(),
		Config.Downloader.MaxConcurrentDownloads.to_string(),
	);

	Downloader.insert(
		"download_timeout_secs".to_string(),
		Config.Downloader.DownloadTimeoutSecs.to_string(),
	);

	Downloader.insert(
		"max_retries".to_string(),
		Config.Downloader.MaxRetries.to_string(),
	);

	Downloader.insert(
		"cache_directory".to_string(),
		Config.Downloader.CacheDirectory.clone(),
	);

	Sections.push(("downloader", Downloader));

	let mut Indexing = BBTreeMap::new();

	Indexing.insert("enabled".to_string(), Config.Indexing.Enabled.to_string());

	Indexing.insert(
		"max_file_size_mb".to_string(),
		Config.Indexing.MaxFileSizeMb.to_string(),
	);

	Indexing
		.insert("file_types".to_string(), Config.Indexing.FileTypes.join(","));

	Indexing.insert(
		"update_interval_minutes".to_string(),
		Config.Indexing.UpdateIntervalMinutes.to_string(),
	);

	Indexing.insert(
		"index_directory".to_string(),
		Config.Indexing.IndexDirectory.clone(),
	);

	Indexing.insert(
		"max_parallel_indexing".to_string(),
		Config.Indexing.MaxParallelIndexing.to_string(),
	);

	Sections.push(("indexing", Indexing));

	let mut Logging = BBTreeMap::new();

	Logging.insert("level".to_string(), Config.Logging.Level.clone());

	Logging.insert(
		"file_path".to_string(),
		Config.Logging.FilePath.clone().unwrap_or_default(),
	);

	Logging.insert(
		"console_enabled".to_string(),
		Config.Logging.ConsoleEnabled.to_string(),
	);

	Logging.insert(
		"max_file_size_mb".to_string(),
		Config.Logging.MaxFileSizeMb.to_string(),
	);

	Logging
		.insert("max_files".to_string(), Config.Logging.MaxFiles.to_string());

	Sections.push(("logging", Logging));

	let mut Performance = BBTreeMap::new();

	Performance.insert(
		"memory_limit_mb".to_string(),
		Config.Performance.MemoryLimitMb.to_string(),
	);

	Performance.insert(
		"cpu_limit_percent".to_string(),
		Config.Performance.CPULimitPercent.to_string(),
	);

	Performance.insert(
		"disk_limit_mb".to_string(),
		Config.Performance.DiskLimitMb.to_string(),
	);

	Performance.insert(
		"background_task_interval_secs".to_string(),
		Config.Performance.BackgroundTaskIntervalSecs.to_string(),
	);

	Sections.push(("performance", Performance));

	Sections
}

use bbtree::unsync::BBTreeMap;

use crate::*;
