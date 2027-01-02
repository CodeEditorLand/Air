//! # LibraryAir::Indexing::Background::ReactorIndexer::Entry::Requested: whether the opt-in background indexing owner is requested

/// Whether the opt-in background indexing owner is requested
/// (`LAND_REACTOR_INDEXING` truthy: `1`, `true`, `on`, `yes` or `enabled`).
/// Off by default, so `StartAll`/`StopAll` keep the legacy path. Desktop
/// `-reactor` profiles compile this feature and their Mountain spawn sets the
/// gate to `1`; base profiles leave both off.
pub fn Fn() -> bool {
	let Value = Hosted::Environment::Read::String(Gate_Env::Const);

	Requested_From(Value.as_deref())
}

use crate::Indexing::Background::ReactorIndexer::Entry::{
	Gate_Env,
	Requested_From::Fn as Requested_From,
};
