//! # LibraryAir::Tracing::TraceGenerator::Methods::Identity::IsValidID: `true` when `Value` is `Length` lowercase hex digits and not all zero

/// `true` when `Value` is `Length` lowercase hex digits and not all zero.
pub(super) fn Fn(Value: &str, Length: usize) -> bool {
	Value.len() == Length
		&& Value
			.bytes()
			.all(|Each| Each.is_ascii_digit() || (b'a'..=b'f').contains(&Each))
		&& Value.bytes().any(|Each| Each != b'0')
}
