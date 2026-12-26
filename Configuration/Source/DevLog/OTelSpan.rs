/// Convenience macro: emit an OTLP span for an Air daemon handler.
/// Usage: `otel_span!("air:indexFile", StartNano, &[("path", &SomePath)]);`
#[macro_export]
macro_rules! otel_span {

	($Name:expr, $Start:expr, $Attrs:expr) => {
		$crate::DevLog::EmitOTLPSpan::Fn(
			$Name,

			$Start,

			$crate::DevLog::NowNano::Fn(),

			$Attrs,
		)
	};

	($Name:expr, $Start:expr) => {
		$crate::DevLog::EmitOTLPSpan::Fn(
			$Name,

			$Start,

			$crate::DevLog::NowNano::Fn(),

			&[],
		)
	};
}
