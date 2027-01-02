//! # LibraryAir::Resilience::CircuitBreaker::Transition: state transitions, success/failure records and recovery attempts

#[path = "Transition/TransitionState.rs"]
pub mod TransitionState;

#[path = "Transition/RecordSuccess.rs"]
pub mod RecordSuccess;

#[path = "Transition/RecordFailure.rs"]
pub mod RecordFailure;

#[path = "Transition/AttemptRecovery.rs"]
pub mod AttemptRecovery;
