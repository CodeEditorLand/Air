//! # LibraryAir::Plugins::Runtime::PluginSandbox::Policy::CPURate: convert a CPU percentage cap to a Windows `CpuRate` in hundredths of a percent of total processor capacity

/// Convert a CPU percentage cap to a Windows `CpuRate` in hundredths of a
/// percent of total processor capacity.
///
/// Returns `None` for an absent, non-finite or non-positive cap. Values are
/// rounded to the nearest hundredth and clamped to `1..=10000` (`0.01 %` to
/// `100 %`), the range `JobObjectCpuRateControlInformation` accepts.
pub fn Fn(MaxCPUPercent: Option<f64>) -> Option<u32> {
	let Percent = MaxCPUPercent?;

	if !Percent.is_finite() || Percent <= 0.0 {
		return None;
	}

	let Hundredths = (Percent * 100.0).round();

	if Hundredths < 1.0 {
		return Some(1);
	}

	if Hundredths > 10000.0 {
		return Some(10000);
	}

	Some(Hundredths as u32)
}
