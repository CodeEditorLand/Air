//! # LibraryAir::Logging::LogContext: structured log context
//!
//! ## Contract
//!
//! - `LogContext { RequestID, TraceID, SpanID, UserID, SessionID, Operation,
//!   Metadata }`: serializable context with serde keys `RequestId`, `TraceId`,
//!   `SpanID`, `UserId`, `SessionId`, `Operation` and `Metadata`.
//! - `LogContext::New(<Operation>) -> Self`: generates UUID v4 request, trace
//!   and span ids, empty metadata and no user or session id.
//! - `LogContext::Validate(&self) -> Result<()>`: refuses an empty `RequestID`,
//!   `TraceID` or `Operation`.
//! - `WithUserID`, `WithSessionID`, `WithMetadata` and `WithMetadataMap`:
//!   builder setters.
//! - `SetLogContext`, `GetLogContext` and `ClearLogContext`: store, clone and
//!   clear the thread-local context; `SetLogContext` logs and ignores an
//!   invalid context.
//! - Refuses an empty `RequestID`, `TraceID` or `Operation`: `Validate` returns
//!   `AirError::Internal` (mechanism: `Result`).
//!
//! ## Limits
//!
//! - The context is thread-local and is not propagated across tasks or threads.
//! - `Validate` does not check `SpanID`, user/session ids or metadata.
//! - `SetLogContext` drops an invalid context after logging the error; it
//!   returns no error to the caller.

use std::collections::HashMap;

use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::Result;
use crate::Utility::GenerateRequestID;
use crate::dev_log;

pub mod LogContext;

pub mod SetLogContext;

pub mod GetLogContext;

pub mod ClearLogContext;
