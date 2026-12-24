/// Log a tagged dev message when `<Tag>` is enabled via `Trace`.
///
/// In `short` mode long paths are aliased and consecutive identical lines are
/// deduplicated.
#[macro_export]
macro_rules! dev_log {

	($Tag:expr, $($Argument:tt)*) => {
		if $crate::DevLog::ConsoleEnabled::Fn()

			&& Console::DevLog::Filter::IsEnabled::Fn($Tag)

		{
			Console::DevLog::Write::Fn::Fn($Tag, &format!($($Argument)*));
		}
	};
}
