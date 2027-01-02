//! # LibraryAir::Updates::Contract::VersionCompare::ComparePreRelease: compare two optional pre-release suffixes per SemVer

/// Compare two optional pre-release suffixes per SemVer.
pub fn Fn(v1: &Option<&str>, v2: &Option<&str>) -> i32 {
	match (v1, v2) {
		(None, None) => 0,

		// A version without a pre-release ranks above one with a suffix.
		(None, Some(_)) => 1,

		(Some(_), None) => -1,

		(Some(a), Some(b)) => {
			let A: Vec<&str> = a.split('.').collect();

			let B: Vec<&str> = b.split('.').collect();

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
