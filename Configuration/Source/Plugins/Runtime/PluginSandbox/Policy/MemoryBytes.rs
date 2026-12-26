/// Convert a megabyte cap to bytes, saturating at `usize::MAX`.
///
/// `None` (unbounded) stays `None`; `Some(0)` yields `Some(0)`.
pub fn Fn(MaxMemoryMb:Option<u64>) -> Option<usize> {
	MaxMemoryMb.map(|Megabytes| {
		let Bytes = Megabytes.saturating_mul(1024 * 1024);

		usize::try_from(Bytes).unwrap_or(usize::MAX)
	})
}
