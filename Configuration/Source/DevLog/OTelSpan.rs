//! # LibraryAir::DevLog::OTelSpan: convenience macro: emit an OTLP span for an Air daemon handler

/// Convenience macro: emit an OTLP span for an Air daemon handler. Compiled out
/// of release builds (`#[cfg(debug_assertions)]`), so neither the start
/// timestamp nor the attributes are evaluated there.
/// Usage: `otel_span!("air:indexFile", StartNano, &[("path", &SomePath)]);`
#[macro_export]
macro_rules! otel_span {
	($Name:expr, $Start:expr, $Attrs:expr) => {{
		#[cfg(debug_assertions)]
		{
			$crate::DevLog::EmitOTLPSpan::Fn(
				$Name,
				$Start,
				$crate::DevLog::NowNano::Fn(),
				$Attrs,
			)
		}
	}};

	($Name:expr, $Start:expr) => {{
		#[cfg(debug_assertions)]
		{
			$crate::DevLog::EmitOTLPSpan::Fn(
				$Name,
				$Start,
				$crate::DevLog::NowNano::Fn(),
				&[],
			)
		}
	}};
}
