//! # LibraryAir::Vine::Server::AirVinegRPCService::Download: download retry, range validation and rollback backup helpers

pub mod DownloadFileWithRetry;

pub mod ValidateRangeSupport;

pub mod PrepareRollbackBackup;

pub mod CleanupRollbackBackup;

pub mod PerformRollback;
