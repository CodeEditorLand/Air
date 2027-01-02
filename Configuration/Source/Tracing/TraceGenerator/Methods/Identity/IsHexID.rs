//! # LibraryAir::Tracing::TraceGenerator::Methods::Identity::IsHexID: `true` when `Value` is exactly `Length` lowercase hex digits

/// `true` when `Value` is exactly `Length` lowercase hex digits.
pub(super) fn Fn(Value: &str, Length: usize) -> bool {
	Value.len() == Length
		&& Value
			.bytes()
			.all(|Each| Each.is_ascii_digit() || (b'a'..=b'f').contains(&Each))
}
