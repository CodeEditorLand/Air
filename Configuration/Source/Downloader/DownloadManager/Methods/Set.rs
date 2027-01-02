//! # LibraryAir::Downloader::DownloadManager::Methods::Set: limit setters, chunked download and `Clone`

pub mod SetBandwidthLimit;

pub mod SetMaxConcurrentDownloads;

pub mod ImplClone;

pub mod DownloadFileWithChunks;

pub mod GetRemoteFileSize;

pub mod DownloadChunk;

pub mod ReassembleChunks;
