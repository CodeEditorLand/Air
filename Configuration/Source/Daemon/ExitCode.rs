//! # Daemon::ExitCode: why the daemon exited
//!
//! ## Contract
//!
//! - `ExitCode`: closed set of daemon exit codes, `Success = 0` through
//!   `UnknownError = 10`, one discriminant per cause.
//! - `From<ExitCode> for i32`: returns the discriminant.
//! - `MUST NOT` collapse two causes onto one code (mechanism: distinct enum
//!   discriminants).
//!
//! ## Limits
//!
//! - No code-to-text or code-to-cause lookup; callers match on the variant.

/// Exit codes for daemon operations.
#[derive(Debug, Clone)]
pub enum ExitCode {

	/// The operation succeeded.
	Success = 0,

	/// The configuration was invalid or could not be read.
	ConfigurationError = 1,

	/// Another daemon instance already holds the lock.
	AlreadyRunning = 2,

	/// The operation lacked the required privileges.
	PermissionDenied = 3,

	/// The system service operation failed.
	ServiceError = 4,

	/// A resource limit or allocation failed.
	ResourceError = 5,

	/// A network operation failed.
	NetworkError = 6,

	/// Authentication failed.
	AuthenticationError = 7,

	/// A file system operation failed.
	FileSystemError = 8,

	/// An internal invariant failed.
	InternalError = 9,

	/// The cause is not known.
	UnknownError = 10,
}

impl From<ExitCode> for i32 {

	fn from(code:ExitCode) -> i32 { code as i32 }
}
