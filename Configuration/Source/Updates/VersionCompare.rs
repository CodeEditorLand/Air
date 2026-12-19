//! # Air::Updates::VersionCompare: dot-separated numeric version comparison
//!
//! ## Contract
//!
//! - `CompareVersions(v1: &str, v2: &str) -> i32`: splits both inputs on `.`,
//!   keeps the segments that parse as `u32`, compares corresponding segments
//!   left to right and returns `1` when `v1 > v2`, `-1` when `v1 < v2` or `0`
//!   when the numeric sequences are equal.
//! - `MUST` return only `-1`, `0` or `1`; a longer numeric sequence with an
//!   equal prefix compares greater.
//!
//! ## Limits
//!
//! - Non-numeric, empty and out-of-range (`u32`) segments are dropped rather
//!   than rejected: `"1.2.x"` compares equal to `"1.2"`, and `"1.2"` is less
//!   than `"1.2.0"`.
//! - Pre-release tags, build metadata and leading-zero semantics are not
//!   interpreted.

/// Compare two dot-separated numeric version strings.
///
/// Returns `1` when `v1 > v2`, `-1` when `v1 < v2`, and `0` when the numeric
/// sequences are equal; segments that do not parse as `u32` are dropped.
pub fn CompareVersions(v1:&str, v2:&str) -> i32 {
	let v1_parts:Vec<u32> =
		v1.split('.').filter_map(|s| s.parse().ok()).collect();

	let v2_parts:Vec<u32> =
		v2.split('.').filter_map(|s| s.parse().ok()).collect();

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

	if v1_parts.len() < v2_parts.len() { -1 } else { 0 }
}
