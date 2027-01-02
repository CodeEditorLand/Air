//! # LibraryAir::Plugins::Runtime::PluginSandbox::Policy::MemoryBytes: convert a megabyte cap to bytes, saturating at `usize::MAX`

/// Convert a megabyte cap to bytes, saturating at `usize::MAX`.
///
/// `None` (unbounded) stays `None`; `Some(0)` yields `Some(0)`.
pub fn Fn(MaxMemoryMb: Option<u64>) -> Option<usize> {
	MaxMemoryMb.map(|Megabytes| {
		usize::try_from(Megabytes.saturating_mul(1024 * 1024))
			.unwrap_or(usize::MAX)
	})
}
