//! # LibraryAir::Indexing::Background::ReactorIndexer::Worker: job execution on the Operations task
//!
//! ## Contract
//!
//! - `Run_Job::Fn`: run one job to its typed result on the operation task,
//!   dispatching watch, single-file, batch and scan jobs.
//! - `Watch_Paths::Fn`: create the recursive watcher over the existing valid
//!   paths and return it inside the report for the owner to install.
//! - `Index_One::Fn`: index (or remove) one file in the shared file index.
//! - `Index_Many::Fn`: apply one batch of paths to the shared file index.
//! - `Scan_Configured::Fn`: run the existing full directory indexer against the
//!   configured index directory and persist the index.
//!
//! ## Limits
//!
//! - Workers never touch owner state directly; they read the shared context,
//!   write the shared `FileIndexRow` behind its `RwLock` and report results
//!   through `Operations`.

#[path = "Worker/Run_Job.rs"]
pub mod Run_Job;

#[path = "Worker/Watch_Paths.rs"]
pub mod Watch_Paths;

#[path = "Worker/Index_One.rs"]
pub mod Index_One;

#[path = "Worker/Index_Many.rs"]
pub mod Index_Many;

#[path = "Worker/Scan_Configured.rs"]
pub mod Scan_Configured;
