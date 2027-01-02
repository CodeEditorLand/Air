//! # LibraryAir::DevLog::DevLog: log a tagged dev message when `<Tag>` is enabled via `Trace`

/// Log a tagged dev message when `<Tag>` is enabled via `Trace`.
///
/// In `short` mode long paths are aliased and consecutive identical lines are
/// deduplicated. The body is compiled only in debug builds
/// (`#[cfg(debug_assertions)]`), so a release build carries no format string,
/// tag lookup or call for a dev-log site.
#[macro_export]
macro_rules! dev_log {

	($Tag:expr, $($Argument:tt)*) => {{
		#[cfg(debug_assertions)]
		{
			if $crate::DevLog::ConsoleEnabled::Fn()

				&& Console::DevLog::Filter::IsEnabled::Fn($Tag)

			{
				Console::DevLog::Write::Fn::Fn($Tag, &format!($($Argument)*));
			}
		}
	}};
}
