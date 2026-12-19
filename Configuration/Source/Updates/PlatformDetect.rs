//! # Air::Updates::PlatformDetect: compile-time platform detection
//!
//! ## Contract
//!
//! - `DetectPlatform() -> PlatformInfo`: resolves OS (`windows`, `macos`,
//!   `linux` or `unknown`), arch (`x64`, `arm64`, `ia32` or `unknown`) and a
//!   preferred `PackageFormat` from `cfg!` predicates.
//! - `Extension(&self) -> &'static str`: returns `exe`, `dmg`, `AppImage`,
//!   `deb` or `rpm`.
//! - `MUST` map an unrecognised OS or architecture to `"unknown"` and fall
//!   back to `PackageFormat::LinuxAppImage` (mechanism: `match` wildcard arm).
//!
//! ## Limits
//!
//! - Never selects `LinuxDeb` or `LinuxRpm`; every Linux target resolves to
//!   `LinuxAppImage`.
//! - Does not inspect Cargo features or runtime state; detection is purely
//!   compile-target based.
//! - `PackageFormat` here duplicates the enums in `Updates::PackageFormat` and
//!   `Updates::Type`.

/// Resolved platform description used to choose an update package format.
#[derive(Debug, Clone)]
pub struct PlatformInfo {
	/// Operating system name.
	pub platform:&'static str,

	/// CPU architecture name.
	pub arch:&'static str,

	/// Preferred package format for this platform.
	pub package_format:PackageFormat,
}

/// OS-native package format for update delivery.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PackageFormat {
	/// Windows `.exe` installer.
	WindowsExe,

	/// macOS `.dmg` disk image.
	MacOSDmg,

	/// Linux AppImage bundle.
	LinuxAppImage,

	/// Debian `.deb` package.
	LinuxDeb,

	/// RPM package.
	LinuxRpm,
}

impl PackageFormat {
	/// File extension for this package format.
	pub fn Extension(&self) -> &'static str {
		match self {
			PackageFormat::WindowsExe => "exe",

			PackageFormat::MacOSDmg => "dmg",

			PackageFormat::LinuxAppImage => "AppImage",

			PackageFormat::LinuxDeb => "deb",

			PackageFormat::LinuxRpm => "rpm",
		}
	}
}

/// Detect the current compile-target platform and preferred package format.
pub fn DetectPlatform() -> PlatformInfo {
	let platform = if cfg!(target_os = "windows") {
		"windows"
	} else if cfg!(target_os = "macos") {
		"macos"
	} else if cfg!(target_os = "linux") {
		"linux"
	} else {
		"unknown"
	};

	let arch = if cfg!(target_arch = "x86_64") {
		"x64"
	} else if cfg!(target_arch = "aarch64") {
		"arm64"
	} else if cfg!(target_arch = "x86") {
		"ia32"
	} else {
		"unknown"
	};

	let package_format = match (platform, arch) {
		("windows", _) => PackageFormat::WindowsExe,

		("macos", _) => PackageFormat::MacOSDmg,

		("linux", _) => PackageFormat::LinuxAppImage,

		_ => PackageFormat::LinuxAppImage,
	};

	PlatformInfo { arch, package_format, platform }
}
