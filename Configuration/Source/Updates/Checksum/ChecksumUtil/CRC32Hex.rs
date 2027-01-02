//! # LibraryAir::Updates::Checksum::ChecksumUtil::CRC32Hex: CRC-32 hex digest of `data` (8 hex digits, zero-padded)

/// CRC-32 hex digest of `data` (8 hex digits, zero-padded).
pub fn Fn(data: &[u8]) -> String { format!("{:08x}", crc32fast::hash(data)) }
