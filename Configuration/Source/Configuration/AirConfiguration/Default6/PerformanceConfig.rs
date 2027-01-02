//! # LibraryAir::Configuration::AirConfiguration::Default6::PerformanceConfig: performance configuration

/// Performance configuration.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PerformanceConfiguration {
	/// Memory usage limit (MB)
	/// Validation: Range [64, 16384] (64MB to 16GB)
	/// Default: 512
	#[serde(
		default = "crate::Configuration::AirConfiguration::Default6::DefaultPerfMemoryLimit::Fn"
	)]
	pub MemoryLimitMb: u32,

	/// CPU usage limit (%)
	/// Validation: Range [10, 100]
	/// Default: 50
	#[serde(
		default = "crate::Configuration::AirConfiguration::Default6::DefaultPerfCPULimit::Fn"
	)]
	pub CPULimitPercent: u32,

	/// Disk usage limit (MB)
	/// Validation: Range [100, 102400] (100MB to 100GB)
	/// Default: 1024
	#[serde(
		default = "crate::Configuration::AirConfiguration::Default6::DefaultPerfDiskLimit::Fn"
	)]
	pub DiskLimitMb: u32,

	/// Background task interval in seconds
	/// Validation: Range [1, 3600] (1 second to 1 hour)
	/// Default: 60
	#[serde(
		default = "crate::Configuration::AirConfiguration::Default6::DefaultPerfTaskInterval::Fn"
	)]
	pub BackgroundTaskIntervalSecs: u64,
}

use serde::{Deserialize, Serialize};
