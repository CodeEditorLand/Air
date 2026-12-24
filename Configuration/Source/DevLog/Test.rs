/// The live console gate follows `SetConsoleEnabled`.
#[test]
fn console_gate_toggles() {
	SetConsoleEnabled(false);

	assert!(!ConsoleEnabled());

	SetConsoleEnabled(true);

	assert!(ConsoleEnabled());
}

use super::ConsoleEnabled::Fn as ConsoleEnabled;
use super::SetConsoleEnabled::Fn as SetConsoleEnabled;
