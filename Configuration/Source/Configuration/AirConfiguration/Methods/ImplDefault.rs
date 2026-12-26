impl Default for Struct {

	fn default() -> Self {
		Self {
			Authentication:AuthConfig {
				CredentialsPath:DefaultAuthCredentialsPath(),

				Enabled:DefaultAuthEnabled(),

				MaxSessions:DefaultAuthMaxSessions(),

				TokenExpirationHours:DefaultAuthTokenExpiration(),
			},

			Downloader:DownloadConfig {
				CacheDirectory:DefaultDownloadCacheDir(),

				DownloadTimeoutSecs:DefaultDownloadTimeout(),

				Enabled:DefaultDownloadEnabled(),

				MaxConcurrentDownloads:DefaultDownloadMaxConcurrent(),

				MaxRetries:DefaultDownloadMaxRetries(),
			},

			Indexing:IndexingConfig {
				Enabled:DefaultIndexingEnabled(),

				FileTypes:DefaultIndexingFileTypes(),

				IndexDirectory:DefaultIndexingDirectory(),

				MaxFileSizeMb:DefaultIndexingMaxFileSize(),

				MaxParallelIndexing:DefaultMaxParallelIndexing(),

				UpdateIntervalMinutes:DefaultIndexingUpdateInterval(),
			},

			Logging:LoggingConfig {
				ConsoleEnabled:DefaultLoggingConsoleEnabled(),

				FilePath:DefaultLoggingFilePath(),

				Level:DefaultLoggingLevel(),

				MaxFileSizeMb:DefaultLoggingMaxFileSize(),

				MaxFiles:DefaultLoggingMaxFiles(),
			},

			Performance:PerformanceConfig {
				BackgroundTaskIntervalSecs:DefaultPerfTaskInterval(),

				CPULimitPercent:DefaultPerfCPULimit(),

				DiskLimitMb:DefaultPerfDiskLimit(),

				MemoryLimitMb:DefaultPerfMemoryLimit(),
			},

			Profile:DefaultProfile(),

			SchemaVersion:DefaultSchemaVersion(),

			Updates:UpdateConfig {
				AutoDownload:DefaultUpdateAutoDownload(),

				AutoInstall:DefaultUpdateAutoInstall(),

				Channel:DefaultUpdateChannel(),

				CheckIntervalHours:DefaultUpdateCheckInterval(),

				Enabled:DefaultUpdateEnabled(),

				UpdateServerURL:DefaultUpdateServerURL(),
			},

			gRPC:gRPCConfig {
				BindAddress:DefaultGRPCBindAddress(),

				MaxConnections:DefaultGRPCMaxConnections(),

				RequestTimeoutSecs:DefaultGRPCRequestTimeout(),
			},
		}
	}
}

use serde::{Deserialize, Serialize};

use crate::Configuration::AirConfiguration::{
	Default::{
		AuthConfig::Struct as AuthConfig,
		DefaultGRPCBindAddress::Fn as DefaultGRPCBindAddress,
		DefaultGRPCMaxConnections::Fn as DefaultGRPCMaxConnections,
		DefaultGRPCRequestTimeout::Fn as DefaultGRPCRequestTimeout,
		DefaultProfile::Fn as DefaultProfile,
		DefaultSchemaVersion::Fn as DefaultSchemaVersion,
		GRPCConfig::Struct as gRPCConfig,
	},
	Default2::{
		DefaultAuthCredentialsPath::Fn as DefaultAuthCredentialsPath,
		DefaultAuthEnabled::Fn as DefaultAuthEnabled,
		DefaultAuthMaxSessions::Fn as DefaultAuthMaxSessions,
		DefaultAuthTokenExpiration::Fn as DefaultAuthTokenExpiration,
		DefaultUpdateCheckInterval::Fn as DefaultUpdateCheckInterval,
		DefaultUpdateEnabled::Fn as DefaultUpdateEnabled,
		UpdateConfig::Struct as UpdateConfig,
	},
	Default3::{
		DefaultDownloadEnabled::Fn as DefaultDownloadEnabled,
		DefaultDownloadMaxConcurrent::Fn as DefaultDownloadMaxConcurrent,
		DefaultUpdateAutoDownload::Fn as DefaultUpdateAutoDownload,
		DefaultUpdateAutoInstall::Fn as DefaultUpdateAutoInstall,
		DefaultUpdateChannel::Fn as DefaultUpdateChannel,
		DefaultUpdateServerURL::Fn as DefaultUpdateServerURL,
		DownloadConfig::Struct as DownloadConfig,
	},
	Default4::{
		DefaultDownloadCacheDir::Fn as DefaultDownloadCacheDir,
		DefaultDownloadMaxRetries::Fn as DefaultDownloadMaxRetries,
		DefaultDownloadTimeout::Fn as DefaultDownloadTimeout,
		DefaultIndexingEnabled::Fn as DefaultIndexingEnabled,
		DefaultIndexingFileTypes::Fn as DefaultIndexingFileTypes,
		DefaultIndexingMaxFileSize::Fn as DefaultIndexingMaxFileSize,
		IndexingConfig::Struct as IndexingConfig,
	},
	Default5::{
		DefaultIndexingDirectory::Fn as DefaultIndexingDirectory,
		DefaultIndexingUpdateInterval::Fn as DefaultIndexingUpdateInterval,
		DefaultLoggingConsoleEnabled::Fn as DefaultLoggingConsoleEnabled,
		DefaultLoggingFilePath::Fn as DefaultLoggingFilePath,
		DefaultLoggingLevel::Fn as DefaultLoggingLevel,
		DefaultMaxParallelIndexing::Fn as DefaultMaxParallelIndexing,
		LoggingConfig::Struct as LoggingConfig,
	},
	Default6::{
		DefaultLoggingMaxFileSize::Fn as DefaultLoggingMaxFileSize,
		DefaultLoggingMaxFiles::Fn as DefaultLoggingMaxFiles,
		DefaultPerfCPULimit::Fn as DefaultPerfCPULimit,
		DefaultPerfDiskLimit::Fn as DefaultPerfDiskLimit,
		DefaultPerfMemoryLimit::Fn as DefaultPerfMemoryLimit,
		DefaultPerfTaskInterval::Fn as DefaultPerfTaskInterval,
		PerformanceConfig::Struct as PerformanceConfig,
	},
	Struct,
};
