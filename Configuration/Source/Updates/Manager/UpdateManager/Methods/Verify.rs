//! # LibraryAir::Updates::Manager::UpdateManager::Methods::Verify: checksum/signature verification, backup, rollback and disk-space checks

pub mod VerifyChecksumWithAlgorithm;

pub mod VerifySignature;

pub mod VerifyPlatformSignature;

pub mod CreateBackup;

pub mod RollbackToBackup;

pub mod RollbackToVersion;

pub mod GetAvailableRollbackVersions;

pub mod ValidateDiskSpace;

pub mod GetDiskSpaceWindows;
