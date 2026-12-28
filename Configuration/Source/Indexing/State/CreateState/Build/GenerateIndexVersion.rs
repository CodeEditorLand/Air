/// Return `{CARGO_PKG_VERSION}-{unix seconds}`.
pub fn Fn() -> String {

	format!("{}-{}", env!("CARGO_PKG_VERSION"), chrono::Utc::now().timestamp())
}
