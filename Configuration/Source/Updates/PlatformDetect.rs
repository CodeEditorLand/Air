//! # Air::Updates::PlatformDetect: compile-time platform detection
//!
//! ## What this is
//!
//! `PlatformInfo` and `PackageFormat` resolved with `cfg!` at compile time
//! (OS, CPU arch, package format and extension) for choosing an update
//! package format with no runtime overhead.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is compile-time detection; unsupported targets
//!   map to the format the cfg arms name.

/// Resolved platform description used to choose an update package format.
#[derive(Debug, Clone)]
pub struct PlatformInfo {
	pub platform:&'static str,

	pub arch:&'static str,

	pub package_format:PackageFormat,
}

/// OS-native package format for update delivery.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PackageFormat {
	WindowsExe,

	MacOSDmg,

	LinuxAppImage,

	LinuxDeb,

	LinuxRpm,
}

impl PackageFormat {
	pub fn extension(&self) -> &'static str {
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
pub fn detect_platform() -> PlatformInfo {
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

	PlatformInfo { platform, arch, package_format }
}
