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
use crate::Configuration::AirConfiguration::Default::AuthConfig::Struct as AuthConfig;
use crate::Configuration::AirConfiguration::Default2::DefaultAuthCredentialsPath::Fn as DefaultAuthCredentialsPath;
use crate::Configuration::AirConfiguration::Default2::DefaultAuthEnabled::Fn as DefaultAuthEnabled;
use crate::Configuration::AirConfiguration::Default2::DefaultAuthMaxSessions::Fn as DefaultAuthMaxSessions;
use crate::Configuration::AirConfiguration::Default2::DefaultAuthTokenExpiration::Fn as DefaultAuthTokenExpiration;
use crate::Configuration::AirConfiguration::Default4::DefaultDownloadCacheDir::Fn as DefaultDownloadCacheDir;
use crate::Configuration::AirConfiguration::Default3::DefaultDownloadEnabled::Fn as DefaultDownloadEnabled;
use crate::Configuration::AirConfiguration::Default3::DefaultDownloadMaxConcurrent::Fn as DefaultDownloadMaxConcurrent;
use crate::Configuration::AirConfiguration::Default4::DefaultDownloadMaxRetries::Fn as DefaultDownloadMaxRetries;
use crate::Configuration::AirConfiguration::Default4::DefaultDownloadTimeout::Fn as DefaultDownloadTimeout;
use crate::Configuration::AirConfiguration::Default::DefaultGRPCBindAddress::Fn as DefaultGRPCBindAddress;
use crate::Configuration::AirConfiguration::Default::DefaultGRPCMaxConnections::Fn as DefaultGRPCMaxConnections;
use crate::Configuration::AirConfiguration::Default::DefaultGRPCRequestTimeout::Fn as DefaultGRPCRequestTimeout;
use crate::Configuration::AirConfiguration::Default5::DefaultIndexingDirectory::Fn as DefaultIndexingDirectory;
use crate::Configuration::AirConfiguration::Default4::DefaultIndexingEnabled::Fn as DefaultIndexingEnabled;
use crate::Configuration::AirConfiguration::Default4::DefaultIndexingFileTypes::Fn as DefaultIndexingFileTypes;
use crate::Configuration::AirConfiguration::Default4::DefaultIndexingMaxFileSize::Fn as DefaultIndexingMaxFileSize;
use crate::Configuration::AirConfiguration::Default5::DefaultIndexingUpdateInterval::Fn as DefaultIndexingUpdateInterval;
use crate::Configuration::AirConfiguration::Default5::DefaultLoggingConsoleEnabled::Fn as DefaultLoggingConsoleEnabled;
use crate::Configuration::AirConfiguration::Default5::DefaultLoggingFilePath::Fn as DefaultLoggingFilePath;
use crate::Configuration::AirConfiguration::Default5::DefaultLoggingLevel::Fn as DefaultLoggingLevel;
use crate::Configuration::AirConfiguration::Default6::DefaultLoggingMaxFileSize::Fn as DefaultLoggingMaxFileSize;
use crate::Configuration::AirConfiguration::Default6::DefaultLoggingMaxFiles::Fn as DefaultLoggingMaxFiles;
use crate::Configuration::AirConfiguration::Default5::DefaultMaxParallelIndexing::Fn as DefaultMaxParallelIndexing;
use crate::Configuration::AirConfiguration::Default6::DefaultPerfCPULimit::Fn as DefaultPerfCPULimit;
use crate::Configuration::AirConfiguration::Default6::DefaultPerfDiskLimit::Fn as DefaultPerfDiskLimit;
use crate::Configuration::AirConfiguration::Default6::DefaultPerfMemoryLimit::Fn as DefaultPerfMemoryLimit;
use crate::Configuration::AirConfiguration::Default6::DefaultPerfTaskInterval::Fn as DefaultPerfTaskInterval;
use crate::Configuration::AirConfiguration::Default::DefaultProfile::Fn as DefaultProfile;
use crate::Configuration::AirConfiguration::Default::DefaultSchemaVersion::Fn as DefaultSchemaVersion;
use crate::Configuration::AirConfiguration::Default3::DefaultUpdateAutoDownload::Fn as DefaultUpdateAutoDownload;
use crate::Configuration::AirConfiguration::Default3::DefaultUpdateAutoInstall::Fn as DefaultUpdateAutoInstall;
use crate::Configuration::AirConfiguration::Default3::DefaultUpdateChannel::Fn as DefaultUpdateChannel;
use crate::Configuration::AirConfiguration::Default2::DefaultUpdateCheckInterval::Fn as DefaultUpdateCheckInterval;
use crate::Configuration::AirConfiguration::Default2::DefaultUpdateEnabled::Fn as DefaultUpdateEnabled;
use crate::Configuration::AirConfiguration::Default3::DefaultUpdateServerURL::Fn as DefaultUpdateServerURL;
use crate::Configuration::AirConfiguration::Default3::DownloadConfig::Struct as DownloadConfig;
use crate::Configuration::AirConfiguration::Default4::IndexingConfig::Struct as IndexingConfig;
use crate::Configuration::AirConfiguration::Default5::LoggingConfig::Struct as LoggingConfig;
use crate::Configuration::AirConfiguration::Default6::PerformanceConfig::Struct as PerformanceConfig;
use crate::Configuration::AirConfiguration::Default2::UpdateConfig::Struct as UpdateConfig;
use crate::Configuration::AirConfiguration::Default::GRPCConfig::Struct as gRPCConfig;
use crate::Configuration::AirConfiguration::Struct;
