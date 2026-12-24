//! # LibraryAir::Updates::Contract::VersionCompare: dot-separated numeric version comparison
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

pub mod CompareVersions;

pub mod Version;

pub mod Split;

pub mod ComparePreRelease;
