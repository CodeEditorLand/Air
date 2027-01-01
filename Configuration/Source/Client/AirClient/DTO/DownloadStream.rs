//! # LibraryAir::Client::AirClient::DTO::DownloadStream: async download stream wrapper
//!
//! ## Contract
//!
//! - `DTODownloadStream`: wraps
//!   `tonic::codec::Streaming<DownloadStreamResponse>` for chunk-by-chunk
//!   iteration.
//! - `Struct::new(<Stream>) -> Struct`: stores the tonic stream.
//! - `Struct::next() ->
//!   Option<Result<DownloadStreamChunk::DTODownloadStreamChunk, AirError>>`:
//!   awaits the next message, maps it to
//!   `DownloadStreamChunk::DTODownloadStreamChunk` (`data` from `chunk`),
//!   returns `None` at end of stream, and maps a tonic error to
//!   `AirError::Network`.
//! - Refuses stream failures by yielding `Some(Err(AirError::Network(...)))`
//!   instead of ending the stream (mechanism: `match`).
//!
//! ## Limits
//!
//! - Does not retry or resume a failed stream; each `next` awaits one message.

#[path = "DownloadStream/New.rs"]
pub mod New;

#[path = "DownloadStream/Next.rs"]
pub mod Next;

/// Async iterator over download stream chunks.
pub struct DTODownloadStream {
	inner: tonic::codec::Streaming<DownloadStreamResponse>,
}

use crate::{
	AirError,
	Client::AirClient::DTO::DownloadStreamChunk,
	Vine::Generated::air::DownloadStreamResponse,
	dev_log,
};
