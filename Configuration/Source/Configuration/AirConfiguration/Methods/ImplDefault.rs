//! # LibraryAir::Configuration::AirConfiguration::Methods::ImplDefault: `Default` for `AirConfiguration`

impl Default for ConfigurationAirConfiguration {
	fn default() -> Self {
		Self {
			Authentication: AuthConfig {
				CredentialsPath: DefaultAuthCredentialsPath(),

				Enabled: DefaultAuthEnabled(),

				MaxSessions: DefaultAuthMaxSessions(),

				TokenExpirationHours: DefaultAuthTokenExpiration(),
			},

			Downloader: DownloadConfig {
				CacheDirectory: DefaultDownloadCacheDir(),

				DownloadTimeoutSecs: DefaultDownloadTimeout(),

				Enabled: DefaultDownloadEnabled(),

				MaxConcurrentDownloads: DefaultDownloadMaxConcurrent(),

				MaxRetries: DefaultDownloadMaxRetries(),
			},

			Indexing: IndexingConfig {
				Enabled: DefaultIndexingEnabled(),

				FileTypes: DefaultIndexingFileTypes(),

				IndexDirectory: DefaultIndexingDirectory(),

				MaxFileSizeMb: DefaultIndexingMaxFileSize(),

				MaxParallelIndexing: DefaultMaxParallelIndexing(),

				UpdateIntervalMinutes: DefaultIndexingUpdateInterval(),
			},

			Logging: LoggingConfig {
				ConsoleEnabled: DefaultLoggingConsoleEnabled(),

				FilePath: DefaultLoggingFilePath(),

				Level: DefaultLoggingLevel(),

				MaxFileSizeMb: DefaultLoggingMaxFileSize(),

				MaxFiles: DefaultLoggingMaxFiles(),
			},

			Performance: PerformanceConfig {
				BackgroundTaskIntervalSecs: DefaultPerfTaskInterval(),

				CPULimitPercent: DefaultPerfCPULimit(),

				DiskLimitMb: DefaultPerfDiskLimit(),

				MemoryLimitMb: DefaultPerfMemoryLimit(),
			},

			Profile: DefaultProfile(),

			SchemaVersion: DefaultSchemaVersion(),

			Updates: UpdateConfig {
				AutoDownload: DefaultUpdateAutoDownload(),

				AutoInstall: DefaultUpdateAutoInstall(),

				Channel: DefaultUpdateChannel(),

				CheckIntervalHours: DefaultUpdateCheckInterval(),

				Enabled: DefaultUpdateEnabled(),

				UpdateServerURL: DefaultUpdateServerURL(),
			},

			gRPC: gRPCConfig {
				BindAddress: DefaultgRPCBindAddress(),

				MaxConnections: DefaultgRPCMaxConnections(),

				RequestTimeoutSecs: DefaultgRPCRequestTimeout(),
			},
		}
	}
}

use serde::{Deserialize, Serialize};

use crate::Configuration::AirConfiguration::{
	ConfigurationAirConfiguration,
	Default::{
		AuthConfig::AuthConfiguration as AuthConfig,
		DefaultProfile::Fn as DefaultProfile,
		DefaultSchemaVersion::Fn as DefaultSchemaVersion,
		DefaultgRPCBindAddress::Fn as DefaultgRPCBindAddress,
		DefaultgRPCMaxConnections::Fn as DefaultgRPCMaxConnections,
		DefaultgRPCRequestTimeout::Fn as DefaultgRPCRequestTimeout,
		gRPCConfig::gRPCConfiguration as gRPCConfig,
	},
	Default2::{
		DefaultAuthCredentialsPath::Fn as DefaultAuthCredentialsPath,
		DefaultAuthEnabled::Fn as DefaultAuthEnabled,
		DefaultAuthMaxSessions::Fn as DefaultAuthMaxSessions,
		DefaultAuthTokenExpiration::Fn as DefaultAuthTokenExpiration,
		DefaultUpdateCheckInterval::Fn as DefaultUpdateCheckInterval,
		DefaultUpdateEnabled::Fn as DefaultUpdateEnabled,
		UpdateConfig::UpdateConfiguration as UpdateConfig,
	},
	Default3::{
		DefaultDownloadEnabled::Fn as DefaultDownloadEnabled,
		DefaultDownloadMaxConcurrent::Fn as DefaultDownloadMaxConcurrent,
		DefaultUpdateAutoDownload::Fn as DefaultUpdateAutoDownload,
		DefaultUpdateAutoInstall::Fn as DefaultUpdateAutoInstall,
		DefaultUpdateChannel::Fn as DefaultUpdateChannel,
		DefaultUpdateServerURL::Fn as DefaultUpdateServerURL,
		DownloadConfig::DownloadConfiguration as DownloadConfig,
	},
	Default4::{
		DefaultDownloadCacheDir::Fn as DefaultDownloadCacheDir,
		DefaultDownloadMaxRetries::Fn as DefaultDownloadMaxRetries,
		DefaultDownloadTimeout::Fn as DefaultDownloadTimeout,
		DefaultIndexingEnabled::Fn as DefaultIndexingEnabled,
		DefaultIndexingFileTypes::Fn as DefaultIndexingFileTypes,
		DefaultIndexingMaxFileSize::Fn as DefaultIndexingMaxFileSize,
		IndexingConfig::IndexingConfiguration as IndexingConfig,
	},
	Default5::{
		DefaultIndexingDirectory::Fn as DefaultIndexingDirectory,
		DefaultIndexingUpdateInterval::Fn as DefaultIndexingUpdateInterval,
		DefaultLoggingConsoleEnabled::Fn as DefaultLoggingConsoleEnabled,
		DefaultLoggingFilePath::Fn as DefaultLoggingFilePath,
		DefaultLoggingLevel::Fn as DefaultLoggingLevel,
		DefaultMaxParallelIndexing::Fn as DefaultMaxParallelIndexing,
		LoggingConfig::LoggingConfiguration as LoggingConfig,
	},
	Default6::{
		DefaultLoggingMaxFileSize::Fn as DefaultLoggingMaxFileSize,
		DefaultLoggingMaxFiles::Fn as DefaultLoggingMaxFiles,
		DefaultPerfCPULimit::Fn as DefaultPerfCPULimit,
		DefaultPerfDiskLimit::Fn as DefaultPerfDiskLimit,
		DefaultPerfMemoryLimit::Fn as DefaultPerfMemoryLimit,
		DefaultPerfTaskInterval::Fn as DefaultPerfTaskInterval,
		PerformanceConfig::PerformanceConfiguration as PerformanceConfig,
	},
};
