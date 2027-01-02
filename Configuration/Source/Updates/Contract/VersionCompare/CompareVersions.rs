//! # LibraryAir::Updates::Contract::VersionCompare::CompareVersions: compare two dot-separated numeric version strings

/// Compare two dot-separated numeric version strings.
///
/// Returns `1` when `v1 > v2`, `-1` when `v1 < v2`, and `0` when the numeric
/// sequences (and any `-pre-release` suffixes) are equal; segments that do not
/// parse as `u32` are dropped.
pub fn Fn(v1: &str, v2: &str) -> i32 {
	let (v1_core, v1_pre) = Split(Version(v1));

	let (v2_core, v2_pre) = Split(Version(v2));

	let v1_parts: Vec<u32> =
		v1_core.split('.').filter_map(|s| s.parse().ok()).collect();

	let v2_parts: Vec<u32> =
		v2_core.split('.').filter_map(|s| s.parse().ok()).collect();

	for (i, part) in v1_parts.iter().enumerate() {
		if i >= v2_parts.len() {
			return 1;
		}

		match part.cmp(&v2_parts[i]) {
			std::cmp::Ordering::Greater => return 1,

			std::cmp::Ordering::Less => return -1,

			std::cmp::Ordering::Equal => continue,
		}
	}

	if v1_parts.len() < v2_parts.len() {
		return -1;
	}

	ComparePreRelease(&v1_pre, &v2_pre)
}

use crate::Updates::Contract::VersionCompare::{
	ComparePreRelease::Fn as ComparePreRelease,
	Split::Fn as Split,
	Version::Fn as Version,
};
