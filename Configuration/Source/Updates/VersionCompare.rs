//! # LibraryAir::Updates::VersionCompare: dot-separated numeric version comparison
//!
//! ## Contract
//!
//! - `CompareVersions(v1: &str, v2: &str) -> i32`: splits both inputs on `.`,
//!   keeps the segments that parse as `u32`, compares corresponding segments
//!   left to right and returns `1` when `v1 > v2`, `-1` when `v1 < v2` or `0`
//!   when the numeric sequences are equal.
//! - `MUST` return only `-1`, `0` or `1`; a longer numeric sequence with an
//!   equal prefix compares greater.
//! - A `-<pre-release>` suffix is compared when the numeric cores are equal: a
//!   version without a suffix is greater than one with a suffix (`1.0.0 >
//!   1.0.0-beta`), and two suffixes compare identifier by identifier (numeric
//!   identifiers numerically, numeric below alphanumeric, alphanumeric
//!   lexically, a longer suffix greater when its prefix is equal).
//! - `+<build>` metadata is ignored.
//!
//! ## Limits
//!
//! - Non-numeric, empty and out-of-range (`u32`) segments are dropped rather
//!   than rejected: `"1.2.x"` compares equal to `"1.2"`, and `"1.2"` is less
//!   than `"1.2.0"`.
//! - Leading-zero semantics are not interpreted.

/// Compare two dot-separated numeric version strings.
///
/// Returns `1` when `v1 > v2`, `-1` when `v1 < v2`, and `0` when the numeric
/// sequences (and any `-pre-release` suffixes) are equal; segments that do not
/// parse as `u32` are dropped.
pub fn CompareVersions(v1:&str, v2:&str) -> i32 {

	let (v1_core, v1_pre) = Split(Version(v1));

	let (v2_core, v2_pre) = Split(Version(v2));

	let v1_parts:Vec<u32> =
		v1_core.split('.').filter_map(|s| s.parse().ok()).collect();

	let v2_parts:Vec<u32> =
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

/// Strip `+build` metadata and return the version text.
fn Version(Text:&str) -> &str {

	match Text.find('+') {
		Some(At) => &Text[..At],

		None => Text,
	}
}

/// Split a version into its numeric core and optional pre-release suffix.
fn Split(Text:&str) -> (&str, Option<&str>) {

	match Text.find('-') {
		Some(At) => (&Text[..At], Some(&Text[At + 1..])),

		None => (Text, None),
	}
}

/// Compare two optional pre-release suffixes per SemVer.
fn ComparePreRelease(v1:&Option<&str>, v2:&Option<&str>) -> i32 {

	match (v1, v2) {
		(None, None) => 0,

		// A version without a pre-release ranks above one with a suffix.
		(None, Some(_)) => 1,

		(Some(_), None) => -1,

		(Some(a), Some(b)) => {
			let A:Vec<&str> = a.split('.').collect();

			let B:Vec<&str> = b.split('.').collect();

			for i in 0..A.len().min(B.len()) {
				let (x, y) = (A[i], B[i]);

				if x == y {
					continue;
				}

				let xn = x.parse::<u64>().ok();

				let yn = y.parse::<u64>().ok();

				match (xn, yn) {
					(Some(xn), Some(yn)) => {
						return match xn.cmp(&yn) {
							std::cmp::Ordering::Greater => 1,

							std::cmp::Ordering::Less => -1,

							std::cmp::Ordering::Equal => 0,
						};
					},

					// Numeric identifiers have lower precedence than
					// alphanumeric ones.
					(Some(_), None) => return -1,

					(None, Some(_)) => return 1,

					(None, None) => {
						return match x.cmp(y) {
							std::cmp::Ordering::Greater => 1,

							std::cmp::Ordering::Less => -1,

							std::cmp::Ordering::Equal => 0,
						};
					},
				}
			}

			match A.len().cmp(&B.len()) {
				std::cmp::Ordering::Greater => 1,

				std::cmp::Ordering::Less => -1,

				std::cmp::Ordering::Equal => 0,
			}
		},
	}
}
