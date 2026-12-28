use crate::Result;

/// Placeholder guard for targets without an implemented OS sandbox.
pub struct Struct;

impl Struct {

	/// Do nothing; `Attach` refuses to sandbox on these targets, so a guard is
	/// never created.
	pub fn Terminate(&self) -> Result<()> { Ok(()) }
}
