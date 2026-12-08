//! # Service Module
//!
//! ## File: Initialize/Service/mod.rs
//!
//! ## Role in Air Architecture
//!
//! Provides initialization functions for all Air daemon services.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod Echo;

pub mod State;

pub mod Health;

pub mod Auth;

pub mod Update;

pub mod Download;

pub mod Index;

pub mod Vine;
