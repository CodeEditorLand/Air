//! # LibraryAir::Indexing::State: file indexer state management
//!
//! ## Contract
//!
//! - `CreateState` (index types and constructors) and `UpdateState` (index
//!   mutation): child modules of the file indexer's state.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; `CreateState` and `UpdateState`
//!   own their operations.
//!
//! Schema index: this file declares its children and holds no definition of
//! its own.

#[path = "State/CreateState.rs"]
pub mod CreateState;

#[path = "State/UpdateState.rs"]
pub mod UpdateState;
