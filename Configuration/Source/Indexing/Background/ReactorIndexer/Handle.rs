//! # LibraryAir::Indexing::Background::ReactorIndexer::Handle: cheap cloneable handle to one running background indexing owner
//!
//! ## Contract
//!
//! - `Struct`: cheap cloneable handle to one running owner; `Inner::Struct`
//!   carries the actor command port and the published view shared by clones.
//! - `Snapshot` returns the newest published snapshot (lock-free, never
//!   awaits); `Subscribe` yields a coalescing watch receiver of snapshots;
//!   `is_closed` reports whether the command port refuses new requests.
//! - `Start`, `Stop`, `Reconfigure`, `IndexFile`, `IndexBatch`, `Drain` and
//!   `Shutdown` map 1:1 to typed `Protocol::Command::Enum` values and await the
//!   typed reply.
//! - `Inner::ImplDrop`: dropping the last handle sends `Shutdown` (best effort
//!   outside a Tokio runtime) so the owner drains and ends.
//!
//! ## Limits
//!
//! - `Snapshot`, `Subscribe` and `is_closed` need no runtime;
//!   `Entry::Start::Fn` requires a Tokio runtime context.

/// Cheap cloneable handle to one running background indexing owner.
#[derive(Clone)]
pub struct Struct {
	pub(super) Inner: Arc<Inner::Struct>,
}

#[path = "Handle/Inner.rs"]
pub mod Inner;

#[path = "Handle/Snapshot.rs"]
pub mod Snapshot;

#[path = "Handle/Subscribe.rs"]
pub mod Subscribe;

#[path = "Handle/IsClosed.rs"]
pub mod IsClosed;

#[path = "Handle/Start.rs"]
pub mod Start;

#[path = "Handle/Stop.rs"]
pub mod Stop;

#[path = "Handle/Reconfigure.rs"]
pub mod Reconfigure;

#[path = "Handle/IndexFile.rs"]
pub mod IndexFile;

#[path = "Handle/IndexBatch.rs"]
pub mod IndexBatch;

#[path = "Handle/Drain.rs"]
pub mod Drain;

#[path = "Handle/Shutdown.rs"]
pub mod Shutdown;

use std::sync::Arc;
