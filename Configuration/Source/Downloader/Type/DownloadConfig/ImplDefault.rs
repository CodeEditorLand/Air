use std::{path::PathBuf, sync::Arc, time::Duration};
use serde::{Deserialize, Serialize};
use crate::Downloader::Type::DownloadPriority::Enum as DownloadPriority;
use crate::Downloader::Type::DownloadConfig::Struct as DownloadConfig;
use crate::Downloader::Type::DownloadConfig::Struct;

impl Default for Struct {
	fn default() -> Self {
		Self {
			ChunkSize:1024 * 1024,

			MaxFileSize:None,

			MaxRetries:3,

			TimeoutSecs:300,

			ValidateDiskSpace:true,

			checksum:String::new(),

			destination:String::new(),

			priority:DownloadPriority::Normal,

			url:String::new(),
		}
	}
}
