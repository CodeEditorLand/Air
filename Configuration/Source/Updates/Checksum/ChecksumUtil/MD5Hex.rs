use sha2::{Digest, Sha256, Sha512};

/// MD5 hex digest of `data`.
pub fn Fn(data:&[u8]) -> String { format!("{:x}", md5::compute(data)) }
