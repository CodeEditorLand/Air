//! # LibraryAir::Resilience::Timeout::Deadline: deadline checks and global deadline/timeout accessors

#[path = "Deadline/DeadlinePassed.rs"]
pub mod DeadlinePassed;

#[path = "Deadline/IsExceeded.rs"]
pub mod IsExceeded;

#[path = "Deadline/GetGlobalDeadline.rs"]
pub mod GetGlobalDeadline;

#[path = "Deadline/GetOperationTimeout.rs"]
pub mod GetOperationTimeout;
